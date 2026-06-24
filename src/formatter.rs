use crate::log_reader::{LogEntry, Severity};
use colored::Colorize;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct AnalysisResult {
    pub severity: String,
    pub problem: String,
    pub root_cause: String,
    pub solution: Vec<String>,
    pub related_lines: Vec<usize>,
}

pub enum OutputFormat {
    Short,
    Long,
    Json,
}

impl OutputFormat {
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "json" => OutputFormat::Json,
            "long" => OutputFormat::Long,
            _ => OutputFormat::Short,
        }
    }
}

pub struct Formatter;

impl Formatter {
    /// Format analysis results for terminal output
    pub fn format_analysis(
        analysis_text: &str,
        logs: &[LogEntry],
        format: OutputFormat,
        critical_only: bool,
    ) -> String {
        match format {
            OutputFormat::Json => Self::format_json(analysis_text, logs),
            OutputFormat::Long => Self::format_long(analysis_text, logs, critical_only),
            OutputFormat::Short => Self::format_short(analysis_text, logs, critical_only),
        }
    }

    fn format_short(analysis_text: &str, logs: &[LogEntry], critical_only: bool) -> String {
        let mut output = String::new();
        
        // Count by severity
        let critical_count = logs.iter().filter(|l| l.severity == Severity::Critical).count();
        let warning_count = logs.iter().filter(|l| l.severity == Severity::Warning).count();
        
        output.push_str(&format!("\n{}\n", "=".repeat(60)).bright_blue().to_string());
        output.push_str(&"📊 LOG ANALİZ ÖZETİ\n".bright_white().bold().to_string());
        output.push_str(&format!("{}\n\n", "=".repeat(60)).bright_blue().to_string());
        
        if critical_only && critical_count == 0 {
            output.push_str(&"✅ Kritik hata bulunamadı.\n".green().to_string());
            return output;
        }
        
        output.push_str(&format!("Toplam Log Satırı: {}\n", logs.len().to_string().bright_white()));
        output.push_str(&format!("🔴 Kritik: {}\n", critical_count.to_string().red().bold()));
        output.push_str(&format!("🟡 Uyarı: {}\n", warning_count.to_string().yellow().bold()));
        output.push_str(&format!("🟢 Bilgi: {}\n\n", (logs.len() - critical_count - warning_count).to_string().green()));
        
        if !analysis_text.is_empty() {
            output.push_str(&"🤖 AI ANALİZİ:\n".bright_magenta().bold().to_string());
            output.push_str(&format!("{}\n", analysis_text));
        }
        
        output
    }

    fn format_long(analysis_text: &str, logs: &[LogEntry], critical_only: bool) -> String {
        let mut output = String::new();
        
        output.push_str(&Self::format_short(analysis_text, logs, critical_only));
        
        output.push_str(&format!("\n{}\n", "-".repeat(60)).bright_blue().to_string());
        output.push_str(&"📝 DETAYLI LOG LİSTESİ\n".bright_white().bold().to_string());
        output.push_str(&format!("{}\n\n", "-".repeat(60)).bright_blue().to_string());
        
        for log in logs {
            if critical_only && log.severity != Severity::Critical {
                continue;
            }
            
            let severity_display = log.severity.display();
            let timestamp = log.timestamp.as_deref().unwrap_or("N/A");
            
            output.push_str(&format!(
                "[{}] {} | {}: {}\n",
                (log.line_number + 1).to_string().bright_black(),
                severity_display,
                timestamp.bright_black(),
                log.message
            ));
        }
        
        output
    }

    fn format_json(analysis_text: &str, logs: &[LogEntry]) -> String {
        let critical_logs: Vec<_> = logs.iter().filter(|l| l.severity == Severity::Critical).collect();
        let warning_logs: Vec<_> = logs.iter().filter(|l| l.severity == Severity::Warning).collect();
        
        let json_output = serde_json::json!({
            "summary": {
                "total_lines": logs.len(),
                "critical_count": critical_logs.len(),
                "warning_count": warning_logs.len(),
                "info_count": logs.len() - critical_logs.len() - warning_logs.len()
            },
            "ai_analysis": analysis_text,
            "critical_logs": critical_logs.iter().map(|l| {
                serde_json::json!({
                    "line": l.line_number + 1,
                    "timestamp": l.timestamp,
                    "message": l.message
                })
            }).collect::<Vec<_>>(),
            "warning_logs": warning_logs.iter().map(|l| {
                serde_json::json!({
                    "line": l.line_number + 1,
                    "timestamp": l.timestamp,
                    "message": l.message
                })
            }).collect::<Vec<_>>()
        });
        
        serde_json::to_string_pretty(&json_output).unwrap_or_else(|e| {
            format!("{{\"error\": \"Failed to serialize JSON: {}\"}}", e)
        })
    }

    /// Print formatted output to stdout
    pub fn print(
        analysis_text: &str,
        logs: &[LogEntry],
        format: OutputFormat,
        critical_only: bool,
    ) {
        let output = Self::format_analysis(analysis_text, logs, format, critical_only);
        println!("{}", output);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_format_from_str() {
        assert!(matches!(OutputFormat::from_str("json"), OutputFormat::Json));
        assert!(matches!(OutputFormat::from_str("LONG"), OutputFormat::Long));
        assert!(matches!(OutputFormat::from_str("short"), OutputFormat::Short));
    }

    #[test]
    fn test_format_short_basic() {
        let logs = vec![
            LogEntry {
                timestamp: None,
                source: "test".to_string(),
                severity: Severity::Critical,
                message: "ERROR: Test error".to_string(),
                line_number: 0,
            },
        ];
        
        let output = Formatter::format_short("", &logs, false);
        assert!(output.contains("Kritik: 1"));
        assert!(output.contains("Toplam Log Satırı: 1"));
    }
}
