# Testing Guide for Indexa Daemon

## Manual Testing

### 1. Build and Start the Daemon

```bash
# Build release version
cargo build --release

# Start the daemon
cargo run --release
```

You should see output indicating:
- Configuration loaded/created
- Initial directory scan started
- Directories being watched
- API server listening on http://127.0.0.1:8080

### 2. Test Health Endpoint

In a new terminal:
```bash
curl http://localhost:8080/health
```

Expected response:
```json
{
  "status": "healthy",
  "service": "indexa-daemon"
}
```

### 3. Test Search Functionality

Create some test files:
```bash
mkdir -p /tmp/test_files
echo "Rust is a systems programming language" > /tmp/test_files/rust.txt
echo "Python is great for scripting" > /tmp/test_files/python.txt
echo "JavaScript powers the web" > /tmp/test_files/js.txt
```

Update `config.json` to watch the test directory:
```json
{
  "watched_directories": ["/tmp/test_files"],
  "file_extensions": ["txt"],
  "index_path": "index_data",
  "api_port": 8080
}
```

Restart the daemon and wait a few seconds for indexing to complete.

Test searches:
```bash
# Search for "Rust"
curl "http://localhost:8080/search?q=Rust&limit=10"

# Search for "programming"
curl "http://localhost:8080/search?q=programming&limit=10"

# Search for "Python"
curl "http://localhost:8080/search?q=Python&limit=10"
```

### 4. Test Real-time File Watching

With the daemon running, create a new file:
```bash
echo "New file about indexing and search" > /tmp/test_files/new.txt
```

Wait 5-10 seconds for the commit interval, then search:
```bash
curl "http://localhost:8080/search?q=indexing&limit=10"
```

The new file should appear in results.

### 5. Test File Deletion

Delete a file:
```bash
rm /tmp/test_files/rust.txt
```

Wait for the commit, then search:
```bash
curl "http://localhost:8080/search?q=Rust&limit=10"
```

Eventually, the deleted file will be removed from search results (after segment merge).

## Automated Tests

Run integration tests (requires daemon to be running):
```bash
# In one terminal, start the daemon
cargo run

# In another terminal, run tests
cargo test -- --ignored
```

## Performance Testing

### Index Size Test
```bash
# Create many test files
for i in {1..1000}; do
  echo "Test file number $i with some content" > /tmp/test_files/file_$i.txt
done

# Restart daemon to index all files
# Check index size
du -sh index_data/
```

### Search Performance
```bash
# Time a search query
time curl "http://localhost:8080/search?q=test&limit=100"
```

## Windows-Specific Testing

On Windows:
1. Start the daemon - it should appear in the system tray
2. Right-click the tray icon
3. Test "Open Config" - should open config.json in Notepad
4. Test "Quit" - should stop the daemon gracefully

## Expected Behaviors

- ✅ Daemon starts without errors
- ✅ Config file created on first run
- ✅ Initial scan completes successfully
- ✅ Health endpoint returns 200 OK
- ✅ Search returns valid JSON with results
- ✅ New files are automatically indexed within ~5-10 seconds
- ✅ Only configured file extensions are indexed
- ✅ API responds within milliseconds for typical queries
- ✅ Windows: Systray icon appears and menu works

## Troubleshooting

### Port Already in Use
Change `api_port` in config.json to another port (e.g., 8081).

### No Search Results
- Verify files exist in watched directories
- Check file extensions match configuration
- Wait 5-10 seconds after adding files (commit interval)
- Check daemon logs for errors

### Index Lock Error
- Only one daemon instance can run at a time
- Delete index_data/ directory if lock persists after stopping daemon

### Permission Errors
- Ensure daemon has read access to watched directories
- On Windows, run as administrator if needed
