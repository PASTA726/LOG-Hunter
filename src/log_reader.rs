use colored::Colorize;

/// Log entry severity levels
#[derive(Debug, Clone, PartialEq)]
pub enum Severity {
    Critical,
    Warning,
    Info,
}

impl Severity {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "critical" | "error" | "fatal" => Severity::Critical,
            "warning" | "warn" => Severity::Warning,
            _ => Severity::Info,
        }
    }

    pub fn display(&self) -> colored::ColoredString {
        match self {
            Severity::Critical => "🔴 KRİTİK".red(),
            Severity::Warning => "🟡 UYARI".yellow(),
            Severity::Info => "🟢 BİLGİ".green(),
        }
    }
}

/// Parsed log entry
#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: Option<String>,
    pub source: String,
    pub severity: Severity,
    pub message: String,
    pub line_number: usize,
}

/// Reads logs from various sources
pub struct LogReader;

impl LogReader {
    /// Read logs from a command output (e.g., journalctl, dmesg)
    pub async fn read_from_command(cmd: &str, max_lines: usize) -> anyhow::Result<Vec<LogEntry>> {
        use tokio::process::Command;
        
        let parts: Vec<&str> = cmd.split_whitespace().collect();
        let output = if parts.is_empty() {
            return Err(anyhow::anyhow!("Empty command"));
        } else {
            Command::new(parts[0])
                .args(&parts[1..])
                .output()
                .await?
        };

        let stdout = String::from_utf8_lossy(&output.stdout);
        Ok(Self::parse_log_content(&stdout, max_lines))
    }

    /// Read logs from a file
    pub async fn read_from_file(path: &str, max_lines: usize) -> anyhow::Result<Vec<LogEntry>> {
        use tokio::fs::File;
        use tokio::io::AsyncBufReadExt;
        
        let file = File::open(path).await?;
        let reader = tokio::io::BufReader::new(file);
        let mut lines = reader.lines();
        let mut entries = Vec::new();
        let mut line_number = 0;

        while let Ok(Some(line)) = lines.next_line().await {
            if line_number >= max_lines {
                break;
            }
            entries.push(Self::parse_line(&line, line_number));
            line_number += 1;
        }

        Ok(entries)
    }

    /// Read logs from stdin
    pub async fn read_from_stdin(max_lines: usize) -> anyhow::Result<Vec<LogEntry>> {
        use tokio::io::{self, AsyncBufReadExt};
        
        let stdin = io::stdin();
        let reader = io::BufReader::new(stdin);
        let mut lines = reader.lines();
        let mut entries = Vec::new();
        let mut line_number = 0;

        while let Ok(Some(line)) = lines.next_line().await {
            if line_number >= max_lines {
                break;
            }
            entries.push(Self::parse_line(&line, line_number));
            line_number += 1;
        }

        Ok(entries)
    }

    /// Parse log content into structured entries
    fn parse_log_content(content: &str, max_lines: usize) -> Vec<LogEntry> {
        content
            .lines()
            .take(max_lines)
            .enumerate()
            .map(|(idx, line)| Self::parse_line(line, idx))
            .collect()
    }

    /// Parse a single log line
    fn parse_line(line: &str, line_number: usize) -> LogEntry {
        // Simple regex-based parsing for common log formats
        lazy_static::lazy_static! {
            static ref LOG_REGEX: regex::Regex = regex::Regex::new(
                r"(?x)
                (?P<timestamp>\d{4}-\d{2}-\d{2}[T\s]\d{2}:\d{2}:\d{2}[^\s]*)?\s*
                (?P<level>ERROR|WARN|INFO|DEBUG|CRITICAL|FATAL)?\s*
                (?P<message>.*)"
            ).unwrap();
        }

        let (timestamp, level, message) = if let Some(caps) = LOG_REGEX.captures(line) {
            (
                caps.name("timestamp").map(|m| m.as_str().to_string()),
                caps.name("level").map(|m| m.as_str().to_string()),
                caps.name("message").map(|m| m.as_str().to_string()).unwrap_or_else(|| line.to_string()),
            )
        } else {
            (None, None, line.to_string())
        };

        LogEntry {
            timestamp,
            source: "unknown".to_string(),
            severity: level
                .as_deref()
                .map(Severity::from_str)
                .unwrap_or(Severity::Info),
            message,
            line_number,
        }
    }
}

// Add lazy_static dependency for regex
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_severity_from_str() {
        assert_eq!(Severity::from_str("error"), Severity::Critical);
        assert_eq!(Severity::from_str("WARNING"), Severity::Warning);
        assert_eq!(Severity::from_str("info"), Severity::Info);
    }

    #[test]
    fn test_parse_line_basic() {
        let entry = LogReader::parse_line("ERROR Something went wrong", 0);
        assert_eq!(entry.severity, Severity::Critical);
        assert!(entry.message.contains("Something went wrong"));
    }
}
