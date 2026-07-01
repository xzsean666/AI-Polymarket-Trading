use anyhow::{Context, Result};
use shared_types::PromptRecord;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct PromptManager {
    directory: PathBuf,
}

impl PromptManager {
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    pub fn render(&self, name: &str, variables: &BTreeMap<String, String>) -> Result<PromptRecord> {
        let path = self.prompt_path(name);
        let template = fs::read_to_string(&path)
            .with_context(|| format!("failed to read prompt template {}", path.display()))?;
        let version = parse_version(&template);
        let rendered_text = render_template(&template, variables);

        Ok(PromptRecord {
            name: name.to_string(),
            version,
            rendered_text,
        })
    }

    fn prompt_path(&self, name: &str) -> PathBuf {
        self.directory.join(format!("{name}.txt"))
    }
}

fn parse_version(template: &str) -> String {
    template
        .lines()
        .find_map(|line| line.trim().strip_prefix("# version:"))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("unversioned")
        .to_string()
}

fn render_template(template: &str, variables: &BTreeMap<String, String>) -> String {
    let mut rendered = template.to_string();

    for (key, value) in variables {
        rendered = rendered.replace(&format!("{{{{{key}}}}}"), value);
    }

    rendered
}

pub fn prompt_directory_exists(path: &Path) -> bool {
    path.is_dir()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn render_template_replaces_known_variables() {
        let mut variables = BTreeMap::new();
        variables.insert("question".to_string(), "Will X happen?".to_string());

        let rendered = render_template("Question: {{question}}", &variables);

        assert_eq!(rendered, "Question: Will X happen?");
    }

    #[test]
    fn parse_version_reads_first_version_marker() {
        let version = parse_version("# version: v7\nBody");

        assert_eq!(version, "v7");
    }
}
