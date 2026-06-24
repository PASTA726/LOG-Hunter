use crate::log_reader::{LogEntry, Severity};
use reqwest::Client;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    prompt: String,
    stream: bool,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    response: String,
}

pub struct AIAnalyzer {
    client: Client,
    ollama_url: String,
    model: String,
}

impl AIAnalyzer {
    pub fn new(ollama_url: &str, model: &str) -> Self {
        Self {
            client: Client::new(),
            ollama_url: ollama_url.to_string(),
            model: model.to_string(),
        }
    }

    /// Build the analysis prompt for the LLM
    fn build_prompt(&self, logs: &[LogEntry]) -> String {
        let log_content: String = logs
            .iter()
            .map(|e| format!("Line {}: {}", e.line_number + 1, e.message))
            .collect::<Vec<_>>()
            .join("\n");

        format!(
            r#"Sen bir Linux sistem uzmanısın. Aşağıdaki logları analiz et:

LOGS:
{}

Şu formatta yanıt ver:
🔴 KRİTİK / 🟡 UYARI / 🟢 BİLGİ
- Sorun: [Kısa açıklama]
- Kök Neden: [Analiz]
- Çözüm: [Adım adım]
- İlgili Loglar: [Satır numaraları]

Önemli: Sadece tespit edilen sorunları raporla. Eğer kritik bir sorun yoksa "No critical issues found" yaz."#,
            log_content
        )
    }

    /// Analyze logs using Ollama API
    pub async fn analyze(&self, logs: &[LogEntry]) -> anyhow::Result<String> {
        if logs.is_empty() {
            return Ok("Analiz edilecek log bulunamadı.".to_string());
        }

        let prompt = self.build_prompt(logs);
        let request = OllamaRequest {
            model: self.model.clone(),
            prompt,
            stream: false,
        };

        let url = format!("{}/api/generate", self.ollama_url);
        
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .error_for_status()?
            .json::<OllamaResponse>()
            .await?;

        Ok(response.response)
    }

    /// Classify a single log entry
    pub async fn classify_entry(&self, entry: &LogEntry) -> anyhow::Result<Severity> {
        let prompt = format!(
            "Classify this log entry as 'critical', 'warning', or 'info':\n{}",
            entry.message
        );

        let request = OllamaRequest {
            model: self.model.clone(),
            prompt,
            stream: false,
        };

        let url = format!("{}/api/generate", self.ollama_url);
        
        let response = self.client
            .post(&url)
            .json(&request)
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        // Simple keyword matching for classification
        let response_lower = response.to_lowercase();
        if response_lower.contains("critical") || response_lower.contains("error") {
            Ok(Severity::Critical)
        } else if response_lower.contains("warning") || response_lower.contains("warn") {
            Ok(Severity::Warning)
        } else {
            Ok(Severity::Info)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_prompt() {
        let analyzer = AIAnalyzer::new("http://localhost:11434", "llama3.1");
        let logs = vec![
            LogEntry {
                timestamp: None,
                source: "test".to_string(),
                severity: Severity::Critical,
                message: "ERROR: Connection failed".to_string(),
                line_number: 0,
            },
        ];

        let prompt = analyzer.build_prompt(&logs);
        assert!(prompt.contains("Line 1: ERROR: Connection failed"));
        assert!(prompt.contains("Sen bir Linux sistem uzmanısın"));
    }
}
