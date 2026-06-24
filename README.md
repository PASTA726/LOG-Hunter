#IA helpme if you hate AI dont use it 

# 🔍 LOG Hunter

AI-powered local log analyzer for Linux systems using Ollama.

## Features

- 🔒 **Privacy-first**: Logs never leave your machine (local LLM)
- 🚀 **Fast**: Written in Rust for optimal performance
- 🤖 **Smart**: Uses local LLM (Ollama) for intelligent analysis
- 🎨 **Beautiful**: Colored terminal output with multiple formats
- 📊 **Multi-source**: Support for journalctl, dmesg, files, and stdin
- 🎯 **Smart Filtering**: Critical-only mode for quick triage

## Prerequisites

1. **Rust** (install from [rustup.rs](https://rustup.rs))
2. **Ollama** (install from [ollama.ai](https://ollama.ai))
3. At least one Ollama model (e.g., llama3.1, mistral)

```bash
# Install Ollama
curl -fsSL https://ollama.ai/install.sh | sh

# Pull a model
ollama pull llama3.1

# Start Ollama server
ollama serve
```

## Installation

### From Source

```bash
git clone https://github.com/PASTA726/LOG-Hunter.git
cd log-hunter
cargo build --release
sudo cp target/release/log-hunter /usr/local/bin/
```

### Using Cargo (when published)

```bash
cargo install log-hunter
```

## Usage

### Basic Examples

```bash
# Analyze last 100 journalctl entries
log-hunter --source "journalctl -n 100"

# Analyze a specific log file
log-hunter --source /var/log/nginx/error.log

# Analyze dmesg output (critical errors only)
log-hunter --source "dmesg" --critical-only

# Use with pipe
journalctl -xe | log-hunter --model mistral

# Export as JSON
log-hunter --source /var/log/syslog --format json > analysis.json

# Use custom Ollama endpoint
log-hunter --source "journalctl -n 50" --ollama-url http://192.168.1.100:11434
```

### Command Line Options

```
Usage: log-hunter [OPTIONS]

Options:
  -s, --source <SOURCE>        Log source (journalctl, dmesg, or file path)
  -m, --model <MODEL>          Ollama model to use [default: llama3.1]
  -f, --format <FORMAT>        Output format: short, long, json [default: short]
  -c, --critical-only          Only show critical errors
      --ollama-url <URL>       Ollama API endpoint [default: http://localhost:11434]
      --max-lines <COUNT>      Maximum number of log lines to analyze [default: 100]
  -h, --help                   Print help
```

## Output Formats

### Short Format (Default)
Summary view with AI analysis and severity counts.

### Long Format
Detailed view with all log entries and line numbers.

### JSON Format
Machine-readable output for integration with other tools.

## Example Output

```
🔍 LOG Hunter başlatılıyor...
Model: llama3.1
Format: short
Max Lines: 100
Kaynak: journalctl -n 50

✅ 50 log satırı okundu.

🤖 Loglar analiz ediliyor...

============================================================
📊 LOG ANALİZ ÖZETİ
============================================================
Toplam Log Satırı: 50
🔴 Kritik: 3
🟡 Uyarı: 7
🟢 Bilgi: 40

🤖 AI ANALİZİ:
🔴 KRİTİK
- Sorun: Disk doluluk uyarısı
- Kök Neden: /var/log partition %95 dolu
- Çözüm: 
  1. Eski logları temizle: journalctl --vacuum-time=7d
  2. Log rotation ayarlarını kontrol et
  3. Büyük dosyaları bul: du -sh /var/log/*
- İlgili Loglar: [12, 23, 45]
```

## Architecture

```
LOG Hunter
├── CLI Parser (clap)
├── Log Reader
│   ├── Command output (journalctl, dmesg)
│   ├── File reader
│   └── STDIN reader
├── AI Analyzer (Ollama API)
│   ├── Prompt engineering
│   ├── Severity classification
│   └── Root cause analysis
└── Formatter
    ├── Short output
    ├── Long output
    └── JSON export
```

## Development

```bash
# Clone the repository
git clone https://github.com/PASTA726/LOG-Hunter.git
cd log-hunter

# Build debug version
cargo build

# Run tests
cargo test

# Run with example logs
cargo run -- --source examples/sample_logs.txt

# Build release version
cargo build --release
```

## Roadmap

- [ ] Configuration file (~/.config/log-hunter/)
- [ ] Parallel log processing
- [ ] Custom prompt templates
- [ ] Alert rules engine
- [ ] Web UI (optional)
- [ ] Docker container support
- [ ] Integration with monitoring tools (Prometheus, Grafana)

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## License

MIT License - see LICENSE file for details.

## Acknowledgments

- [Ollama](https://ollama.ai) for the local LLM runtime
- [Rust](https://rust-lang.org) community for amazing tooling
- All contributors and users

---

**Made with ❤️ using Rust and AI**
🔍 AI-powered local log analyzer for Linux. Analyzes logs using local LLM (Ollama) and provides intelligent error detection &amp; solutions.
