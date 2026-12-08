//! Multi-file project loading.
//!
//! A Jian project is a directory of `.ji` files connected by `import "path"`
//! lines. Imports are textual inclusions, resolved relative to the importing
//! file: every struct and function joins one global namespace. Loading assigns
//! each file a disjoint line range so merged diagnostics can be mapped back to
//! the file they came from.

use crate::ast::Module;
use crate::diag::{Diag, Span};
use crate::lexer;
use crate::parser;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct FileRange {
    pub path: PathBuf,
    pub start: u32,
    pub end: u32,
}

pub struct Project {
    pub module: Module,
    pub files: Vec<FileRange>,
}

struct Loader {
    files: Vec<FileRange>,
    loaded: HashSet<PathBuf>,
    next_line: u32,
    diags: Vec<Diag>,
}

pub fn load(entry: &Path) -> Result<Project, Vec<Diag>> {
    let mut loader = Loader {
        files: Vec::new(),
        loaded: HashSet::new(),
        next_line: 1,
        diags: Vec::new(),
    };
    match loader.file(entry) {
        Ok(module) => Ok(Project {
            module,
            files: loader.files,
        }),
        Err(()) => Err(loader.diags),
    }
}

impl Loader {
    fn file(&mut self, path: &Path) -> Result<Module, ()> {
        let key = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        if !self.loaded.insert(key) {
            // Already included (also breaks import cycles).
            return Ok(Module {
                imports: Vec::new(),
                externs: Vec::new(),
                structs: Vec::new(),
                fns: Vec::new(),
            });
        }
        let display = path.display().to_string();
        let source = match fs::read_to_string(path) {
            Ok(source) => source,
            Err(e) => {
                self.diags.push(
                    Diag::new(
                        Span::new(1, 1),
                        format!("cannot read `{}`: {e}", path.display()),
                    )
                    .with_file(display),
                );
                return Err(());
            }
        };

        let start = self.next_line;
        let lines = source.matches('\n').count() as u32 + 1;
        let end = start + lines - 1;
        self.next_line = end + 1;
        self.files.push(FileRange {
            path: path.to_path_buf(),
            start,
            end,
        });

        let tokens = match lexer::lex_at(&source, start) {
            Ok(tokens) => tokens,
            Err(diag) => {
                self.diags.push(rebase(diag, start, &display));
                return Err(());
            }
        };
        let parsed = match parser::parse(&tokens) {
            Ok(module) => module,
            Err(diag) => {
                self.diags.push(rebase(diag, start, &display));
                return Err(());
            }
        };

        let parent = path.parent().unwrap_or_else(|| Path::new("."));
        let mut externs = Vec::new();
        let mut structs = Vec::new();
        let mut fns = Vec::new();
        for import in &parsed.imports {
            let resolved = parent.join(&import.path);
            if !resolved.exists() {
                self.diags.push(
                    rebase(
                        Diag::new(
                            import.span,
                            format!(
                                "cannot import `{}` (looked for {})",
                                import.path,
                                resolved.display()
                            ),
                        ),
                        start,
                        &display,
                    )
                    .with_hint("paths are relative to the importing file"),
                );
                return Err(());
            }
            let sub = self.file(&resolved)?;
            externs.extend(sub.externs);
            structs.extend(sub.structs);
            fns.extend(sub.fns);
        }
        externs.extend(parsed.externs);
        structs.extend(parsed.structs);
        fns.extend(parsed.fns);
        Ok(Module {
            imports: parsed.imports,
            externs,
            structs,
            fns,
        })
    }
}

/// Turn a span in the merged line space back into a span in its own file.
fn rebase(diag: Diag, start: u32, file: &str) -> Diag {
    let mut diag = diag.with_file(file);
    diag.span.line = diag.span.line.saturating_sub(start) + 1;
    diag
}

/// Map checker diagnostics (which only have merged line numbers) back to files.
pub fn remap(diags: &mut [Diag], files: &[FileRange]) {
    for diag in diags {
        if diag.file.is_some() {
            continue;
        }
        if let Some(file) = files
            .iter()
            .find(|f| diag.span.line >= f.start && diag.span.line <= f.end)
        {
            diag.span.line = diag.span.line - file.start + 1;
            diag.file = Some(file.path.display().to_string());
        }
    }
}
