use std::io::Write;
use std::process::{Command, Stdio};

fn frame(body: &str) -> Vec<u8> {
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body).into_bytes()
}

#[test]
fn language_server_initializes_hovers_formats_and_reports_errors() {
    let exe = env!("CARGO_BIN_EXE_jian");
    let mut child = Command::new(exe)
        .arg("lsp")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let uri = "file:///tmp/jian-lsp-test.ji";
    let messages = [
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#,
        r#"{"jsonrpc":"2.0","method":"initialized","params":{}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///tmp/jian-lsp-test.ji","languageId":"jian","version":1,"text":"fn main() { print(1) }\n"}}}"#,
        r#"{"jsonrpc":"2.0","id":2,"method":"textDocument/hover","params":{"textDocument":{"uri":"file:///tmp/jian-lsp-test.ji"},"position":{"line":0,"character":3}}}"#,
        r#"{"jsonrpc":"2.0","id":3,"method":"textDocument/formatting","params":{"textDocument":{"uri":"file:///tmp/jian-lsp-test.ji"},"options":{}}}"#,
        r#"{"jsonrpc":"2.0","method":"textDocument/didChange","params":{"textDocument":{"uri":"file:///tmp/jian-lsp-test.ji","version":2},"contentChanges":[{"text":"fn main() { print(missing()) }\n"}]}}"#,
        r#"{"jsonrpc":"2.0","id":4,"method":"shutdown","params":null}"#,
        r#"{"jsonrpc":"2.0","method":"exit","params":null}"#,
    ];
    for message in messages {
        stdin.write_all(&frame(message)).unwrap();
    }
    drop(stdin);

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("\"hoverProvider\":true"), "{text}");
    assert!(
        text.contains("\"documentFormattingProvider\":true"),
        "{text}"
    );
    assert!(text.contains("textDocument/publishDiagnostics"), "{text}");
    assert!(text.contains("fn main()"), "{text}");
    assert!(text.contains("\"newText\""), "{text}");
    assert!(text.contains("unknown function"), "{text}");
    assert!(text.contains(&format!("\"uri\":\"{uri}\"")), "{text}");
    assert!(text.contains("\"id\":4"), "{text}");
}
