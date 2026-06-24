mod cli;
mod log_reader;
mod ai_analyzer;
mod formatter;

use clap::Parser;
use colored::Colorize;

mod cli {
    use clap::Parser;

    #[derive(Parser, Debug)]
    #[command(name = "log-hunter")]
    #[command(about = "AI-powered log analyzer using local LLM", long_about = None)]
    pub struct Args {
        /// Log source (journalctl, dmesg, or file path)
        #[arg(short, long)]
        pub source: Option<String>,

        /// Ollama model to use (default: llama3.1)
        #[arg(short, long, default_value = "llama3.1")]
        pub model: String,

        /// Output format (short, long, json)
        #[arg(short, long, default_value = "short")]
        pub format: String,

        /// Only show critical errors
        #[arg(short, long)]
        pub critical_only: bool,

        /// Ollama API endpoint (default: http://localhost:11434)
        #[arg(long, default_value = "http://localhost:11434")]
        pub ollama_url: String,

        /// Maximum number of log lines to analyze
        #[arg(long, default_value = "100")]
        pub max_lines: usize,
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = cli::Args::parse();
    
    println!("{}\n", "🔍 LOG Hunter başlatılıyor...".bright_cyan().bold());
    println!("Model: {}", args.model.bright_white());
    println!("Format: {}", args.format.bright_white());
    println!("Max Lines: {}", args.max_lines.to_string().bright_white());
    
    if let Some(source) = &args.source {
        println!("Kaynak: {}", source.bright_green());
    } else {
        println!("Kaynak: {}", "stdin".bright_yellow());
    }
    
    if args.critical_only {
        println!("Filtre: {}\n", "Sadece kritik hatalar".red().bold());
    } else {
        println!();
    }
    
    // Read logs from source
    let logs = if let Some(source) = &args.source {
        // Check if source is a command or file path
        if source.starts_with('/') || source.contains(".log") {
            log_reader::LogReader::read_from_file(source, args.max_lines).await?
        } else {
            log_reader::LogReader::read_from_command(source, args.max_lines).await?
        }
    } else {
        log_reader::LogReader::read_from_stdin(args.max_lines).await?
    };
    
    println!("{} {} log satırı okundu.\n", "✅".green(), logs.len().to_string().bright_white());
    
    // Initialize AI analyzer
    let analyzer = ai_analyzer::AIAnalyzer::new(&args.ollama_url, &args.model);
    
    // Analyze logs
    println!("{} Loglar analiz ediliyor...\n", "🤖".bright_magenta());
    let analysis_result = analyzer.analyze(&logs).await.unwrap_or_else(|e| {
        format!("⚠️  AI analizi başarısız: {}\nOllama'nın çalıştığından emin olun (ollama serve)", e)
    });
    
    // Format and print output
    let output_format = formatter::OutputFormat::from_str(&args.format);
    formatter::Formatter::print(&analysis_result, &logs, output_format, args.critical_only);
    
    Ok(())
}
