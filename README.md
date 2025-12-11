# Indexa-backend

A high-performance file indexing daemon built in Rust using Tantivy for embedded full-text search.

## Features

- 🔍 **Full-Text Search**: Fast indexing and searching using Tantivy
- 📁 **Real-time Monitoring**: File system watcher for automatic index updates
- 🪟 **Windows Systray**: Runs as a system tray application on Windows
- 🔧 **Configurable**: User-defined folders and file extensions
- 🌐 **REST API**: Local HTTP API for frontend integration
- ✅ **Initial Validation**: Scans and validates index on startup

## Architecture

The daemon consists of several modules:

- **Config**: Manages user configuration (watched directories, file extensions)
- **Indexer**: Tantivy-based indexing engine
- **Watcher**: File system monitoring using `notify`
- **API**: REST API server built with Axum
- **Systray**: Windows system tray integration

## Requirements

- Rust 1.70 or later
- Windows (for systray functionality)

## Installation

### From Source

```bash
# Clone the repository
git clone https://github.com/gabrielgago/Indexa-backend.git
cd Indexa-backend

# Build release version
cargo build --release

# The binary will be in target/release/indexa-daemon (or indexa-daemon.exe on Windows)
```

### Running

On Windows:
```powershell
# Run the daemon
cargo run --release

# Or run the compiled binary
.\target\release\indexa-daemon.exe
```

On Linux/macOS:
```bash
# Run the daemon
cargo run --release

# Or run the compiled binary
./target/release/indexa-daemon
```

### Windows Systray

On Windows, the daemon will appear in the system tray with the following options:
- **Indexa Daemon**: Label showing the service is running
- **Open Config**: Opens the configuration file in Notepad
- **Quit**: Stops the daemon

## Configuration

On first run, the daemon creates a `config.json` file with default settings:

```json
{
  "watched_directories": [
    "/home/user"
  ],
  "file_extensions": [
    "txt",
    "md",
    "pdf",
    "docx",
    "doc"
  ],
  "index_path": "index_data",
  "api_port": 8080
}
```

Edit this file to customize:
- **watched_directories**: Paths to monitor
- **file_extensions**: File types to index
- **index_path**: Where to store the index
- **api_port**: API server port

## API Endpoints

### Search Files
```bash
GET /search?q=query&limit=10
```

**Parameters:**
- `q`: Search query (required)
- `limit`: Maximum results (default: 10)

**Response:**
```json
{
  "query": "search term",
  "results": [
    {
      "path": "/path/to/file.txt",
      "score": 4.5,
      "highlight": "...matching text snippet..."
    }
  ],
  "count": 1
}
```

### Health Check
```bash
GET /health
```

**Response:**
```json
{
  "status": "healthy",
  "service": "indexa-daemon"
}
```

## Usage Examples

### Search via curl
```bash
# Search for files containing "rust"
curl "http://localhost:8080/search?q=rust&limit=5"

# Check daemon health
curl http://localhost:8080/health
```

### Search via Browser
Open your browser and navigate to:
```
http://localhost:8080/search?q=your+search+term
```

## How It Works

1. **Startup**: Loads configuration and creates/opens Tantivy index
2. **Initial Scan**: Recursively scans configured directories and indexes matching files
3. **File Watching**: Monitors directories for changes (create, modify, delete)
4. **Real-time Updates**: Automatically updates index when files change
5. **API Server**: Provides HTTP endpoints for searching
6. **Systray** (Windows): Runs in system tray with quit option

## Development

### Build
```bash
cargo build
```

### Run with Logging
```bash
RUST_LOG=debug cargo run
```

### Test
```bash
cargo test
```

### Format Code
```bash
cargo fmt
```

### Lint
```bash
cargo clippy
```

## Project Structure

```
indexa-backend/
├── src/
│   ├── main.rs           # Entry point and orchestration
│   ├── config.rs         # Configuration management
│   ├── indexer.rs        # Tantivy indexing logic
│   ├── watcher.rs        # File system monitoring
│   ├── api.rs            # REST API server
│   └── systray.rs        # Windows systray integration
├── assets/
│   └── icon.ico          # System tray icon
├── Cargo.toml            # Dependencies
└── README.md             # This file
```

## Dependencies

- **tantivy**: Full-text search engine
- **notify**: File system watcher
- **tokio**: Async runtime
- **axum**: Web framework for API
- **serde**: Serialization/deserialization
- **tray-item**: System tray (Windows)

## Troubleshooting

### Index Issues
If the index becomes corrupted, simply delete the `index_data` directory and restart the daemon. It will perform a fresh scan.

### Permission Errors
Ensure the daemon has read access to the directories you want to monitor.

### Port Already in Use
Change the `api_port` in `config.json` to an available port.

## License

MIT

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
