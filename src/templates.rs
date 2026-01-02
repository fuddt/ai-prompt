use std::fmt;
use std::fs;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateKind {
    Basic,
    Agent,
    Code,
    Long,
}

impl TemplateKind {
    pub fn all() -> &'static [TemplateKind] {
        &[
            TemplateKind::Basic,
            TemplateKind::Agent,
            TemplateKind::Code,
            TemplateKind::Long,
        ]
    }

    pub fn content(&self) -> io::Result<String> {
        let template_name = match self {
            TemplateKind::Basic => "basic.md",
            TemplateKind::Agent => "agent.md",
            TemplateKind::Code => "code.md",
            TemplateKind::Long => "long.md",
        };

        let mut path = Self::template_dir_path()?;
        path.push(template_name);
        fs::read_to_string(path)
    }

    fn template_dir_path() -> io::Result<PathBuf> {
        let mut path = dirs::config_dir().ok_or_else(|| {
            io::Error::new(io::ErrorKind::NotFound, "Could not find config directory")
        })?;
        path.push("ai-prompt");
        Ok(path)
    }
}

impl fmt::Display for TemplateKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            TemplateKind::Basic => "basic: 万能・バランス型",
            TemplateKind::Agent => "agent: 自律判断型AIエージェント向け",
            TemplateKind::Code => "code: コード生成特化",
            TemplateKind::Long => "long: 長期タスク・継続作業向け",
        };
        write!(f, "{}", s)
    }
}