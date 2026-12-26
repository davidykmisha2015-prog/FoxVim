#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterKind {
    Charwise,
    Linewise,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegisterContent {
    pub text: String,
    pub kind: RegisterKind,
}

#[derive(Debug, Default, Clone)]
pub struct Registers {
    unnamed: Option<RegisterContent>,
}

impl Registers {
    pub fn set(&mut self, text: String, kind: RegisterKind) {
        self.unnamed = Some(RegisterContent { text, kind });
    }

    pub fn get(&self) -> Option<&RegisterContent> {
        self.unnamed.as_ref()
    }
}
