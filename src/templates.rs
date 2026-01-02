use std::fmt;
use std::fs;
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

    pub fn content(&self) -> std::io::Result<String> {
        let template_filename = self.filename();

        // Try to load from user's config directory first
        if let Some(mut path) = Self::user_template_path() {
            path.push(template_filename);
            if let Ok(content) = fs::read_to_string(path) {
                return Ok(content);
            }
        }

        // Fallback to embedded template
        let content = self.embedded_content();
        Ok(content)
    }

    fn filename(&self) -> &'static str {
        match self {
            TemplateKind::Basic => "basic.md",
            TemplateKind::Agent => "agent.md",
            TemplateKind::Code => "code.md",
            TemplateKind::Long => "long.md",
        }
    }

    fn user_template_path() -> Option<PathBuf> {
        dirs::config_dir().map(|mut path| {
            path.push("ai-prompt");
            path
        })
    }

    fn embedded_content(&self) -> String {
        let content = match self {
            TemplateKind::Basic => include_str!("templates/basic.md"),
            TemplateKind::Agent => include_str!("templates/agent.md"),
            TemplateKind::Code => include_str!("templates/code.md"),
            TemplateKind::Long => include_str!("templates/long.md"),
        };
        content.to_string()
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