use crate::config::Config;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::sync::{Arc, RwLock};
use tantivy::collector::TopDocs;
use tantivy::query::QueryParser;
use tantivy::schema::*;
use tantivy::{doc, Index, IndexReader, IndexWriter, ReloadPolicy};
use tracing::{debug, info, warn};

#[derive(Clone)]
pub struct Indexer {
    index: Arc<Index>,
    writer: Arc<RwLock<IndexWriter>>,
    reader: Arc<IndexReader>,
    schema: Schema,
    config: Config,
    // Schema fields stored for efficiency
    path_field: Field,
    filename_field: Field,
    content_field: Field,
    size_field: Field,
    modified_field: Field,
}

impl Indexer {
    pub fn new(config: &Config) -> Result<Self> {
        // Create schema
        let mut schema_builder = Schema::builder();
        
        schema_builder.add_text_field("path", TEXT | STORED);
        schema_builder.add_text_field("filename", TEXT | STORED);
        schema_builder.add_text_field("content", TEXT);
        schema_builder.add_i64_field("size", INDEXED | STORED);
        schema_builder.add_date_field("modified", INDEXED | STORED);
        
        let schema = schema_builder.build();
        
        // Get field references
        let path_field = schema.get_field("path").unwrap();
        let filename_field = schema.get_field("filename").unwrap();
        let content_field = schema.get_field("content").unwrap();
        let size_field = schema.get_field("size").unwrap();
        let modified_field = schema.get_field("modified").unwrap();

        // Create or open index
        fs::create_dir_all(&config.index_path)?;
        
        let index = Index::create_in_dir(&config.index_path, schema.clone())
            .or_else(|_| Index::open_in_dir(&config.index_path))?;

        // Create writer with 50MB buffer
        let writer = index.writer(50_000_000)?;
        
        // Create reader
        let reader = index
            .reader_builder()
            .reload_policy(ReloadPolicy::OnCommitWithDelay)
            .try_into()?;

        Ok(Self {
            index: Arc::new(index),
            writer: Arc::new(RwLock::new(writer)),
            reader: Arc::new(reader),
            schema,
            config: config.clone(),
            path_field,
            filename_field,
            content_field,
            size_field,
            modified_field,
        })
    }

    /// Perform initial scan of all watched directories
    pub fn initial_scan(&self) -> Result<()> {
        info!("Starting initial scan and validation...");
        
        for dir in &self.config.watched_directories {
            if dir.exists() && dir.is_dir() {
                info!("Scanning directory: {:?}", dir);
                self.scan_directory(dir)?;
            } else {
                warn!("Directory not found or not accessible: {:?}", dir);
            }
        }
        
        // Commit all changes
        self.commit()?;
        info!("Initial scan completed");
        
        Ok(())
    }

    /// Recursively scan a directory and index files
    fn scan_directory(&self, path: &Path) -> Result<()> {
        if !path.is_dir() {
            return Ok(());
        }

        let entries = fs::read_dir(path)?;
        
        for entry in entries {
            let entry = entry?;
            let file_path = entry.path();
            
            if file_path.is_dir() {
                // Recursively scan subdirectories
                if let Err(e) = self.scan_directory(&file_path) {
                    warn!("Error scanning directory {:?}: {}", file_path, e);
                }
            } else if file_path.is_file() {
                // Index file if it matches configured extensions
                if self.config.should_index(&file_path) {
                    if let Err(e) = self.add_document(&file_path) {
                        warn!("Error indexing file {:?}: {}", file_path, e);
                    }
                }
            }
        }
        
        Ok(())
    }

    /// Add or update a document in the index
    pub fn add_document(&self, path: &Path) -> Result<()> {
        debug!("Indexing file: {:?}", path);
        
        let metadata = fs::metadata(path)
            .context("Failed to read file metadata")?;
        
        let filename = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        
        let path_str = path.to_string_lossy().to_string();
        
        // Read file content (for text files)
        let content = fs::read_to_string(path)
            .unwrap_or_else(|_| String::new());
        
        let modified = metadata.modified()?;
        let modified_timestamp = modified
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs() as i64;

        // Create document using stored field references
        let doc = doc!(
            self.path_field => path_str,
            self.filename_field => filename,
            self.content_field => content,
            self.size_field => metadata.len() as i64,
            self.modified_field => tantivy::DateTime::from_timestamp_secs(modified_timestamp),
        );

        // Delete existing document with same path (update)
        self.delete_document(path)?;

        // Add new document
        let writer = self.writer.write()
            .expect("Failed to acquire write lock on index writer");
        writer.add_document(doc)?;
        
        Ok(())
    }

    /// Remove a document from the index
    pub fn delete_document(&self, path: &Path) -> Result<()> {
        debug!("Removing from index: {:?}", path);
        
        let path_str = path.to_string_lossy().to_string();
        
        let writer = self.writer.write()
            .expect("Failed to acquire write lock on index writer");
        let term = Term::from_field_text(self.path_field, &path_str);
        writer.delete_term(term);
        
        Ok(())
    }

    /// Commit changes to the index
    pub fn commit(&self) -> Result<()> {
        debug!("Committing index changes...");
        let mut writer = self.writer.write()
            .expect("Failed to acquire write lock on index writer");
        writer.commit()?;
        Ok(())
    }

    /// Search the index
    pub fn search(&self, query_str: &str, limit: usize) -> Result<Vec<SearchResult>> {
        self.reader.reload()?;
        let searcher = self.reader.searcher();
        
        let query_parser = QueryParser::for_index(
            &self.index,
            vec![self.filename_field, self.content_field],
        );
        
        let query = query_parser.parse_query(query_str)?;
        
        let top_docs = searcher.search(&query, &TopDocs::with_limit(limit))?;
        
        let mut results = Vec::new();
        
        for (score, doc_address) in top_docs {
            let retrieved_doc: tantivy::TantivyDocument = searcher.doc(doc_address)?;
            
            if let Some(path_value) = retrieved_doc.get_first(self.path_field) {
                let path_str = path_value.as_str().unwrap_or("");
                results.push(SearchResult {
                    path: path_str.to_string(),
                    score: score as f64,
                    highlight: self.generate_highlight(&retrieved_doc, query_str),
                });
            }
        }
        
        Ok(results)
    }

    /// Generate a simple highlight snippet
    fn generate_highlight(&self, doc: &tantivy::TantivyDocument, query: &str) -> String {
        if let Some(content_value) = doc.get_first(self.content_field) {
            let content = content_value.as_str().unwrap_or("");
            // Simple highlighting: find first occurrence
            let query_lower = query.to_lowercase();
            if let Some(pos) = content.to_lowercase().find(&query_lower) {
                let start = pos.saturating_sub(50);
                let end = (pos + query.len() + 50).min(content.len());
                let snippet = &content[start..end];
                return format!("...{}...", snippet);
            }
        }
        
        String::new()
    }
}

#[derive(Debug, serde::Serialize)]
pub struct SearchResult {
    pub path: String,
    pub score: f64,
    pub highlight: String,
}
