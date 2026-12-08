use jian_core::lang::Variant;

/// What the model is asked to write.
#[derive(Clone, Copy)]
pub enum Target {
    Jian(&'static Variant),
    Rust,
}

impl Target {
    pub fn id(self) -> &'static str {
        match self {
            Target::Jian(v) => v.id,
            Target::Rust => "rust",
        }
    }

    pub fn is_rust(self) -> bool {
        matches!(self, Target::Rust)
    }
}
