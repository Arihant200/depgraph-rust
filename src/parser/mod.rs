use crate::graph::Graph;
use std::fs::{self, DirEntry};
use std::io;
use std::path::{ PathBuf};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub mod python_parser;
use python_parser::clean_import;

#[allow(dead_code)]
pub struct ParserStruct {
    keywords: Vec<(String, usize)>,
    pub depgraph: Graph<String>, 
    extension: String,
    // Temporary storage for imports before we link them
    pending_imports: Vec<(String, Vec<String>)>,
}

pub fn calculate_hash<T: Hash>(t: &T) -> u64 {
    let mut s = DefaultHasher::new();
    t.hash(&mut s);
    s.finish()
}

#[allow(dead_code)]
impl ParserStruct {
    pub fn new(extension: String) -> Self {
        Self {
            keywords: Vec::new(),
            depgraph: Graph::new(),
            extension,
            pending_imports: Vec::new(),
        }
    }

    pub fn add_rule(&mut self, keyword: String, position: usize) {
        self.keywords.push((keyword, position));
    }

    // 1. MAIN ENTRY POINT
    pub fn extract_files(&mut self, dir: &PathBuf) -> Result<(), io::Error> {
        // Step 1: Scan all files and build vertices + store imports
        self.scan_directory(dir)?;
        
        // Step 2: Now that all nodes exist, create the edges
        self.connect_edges();
        
        Ok(())
    }

    fn scan_directory(&mut self, dir: &PathBuf) -> Result<(), io::Error> {
        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                
                if path.is_dir() {
                    self.scan_directory(&path)?;
                } else {
                    if let Some(ext) = path.extension() {
                        let ext_str = ext.to_str().unwrap_or("").to_lowercase();
                        if ext_str == self.extension.to_lowercase() {
                            self.parse_file(&entry);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn parse_file(&mut self, file: &DirEntry) {
        let filepath = file.path().to_string_lossy().to_string();
        let clean_file_path = filepath.replace("\\", "/"); 
        
        // Add the Node (Vertex) immediately
        let file_hash = calculate_hash(&clean_file_path);
        self.depgraph.push_vertice(file_hash, clean_file_path.clone());

        let contents = fs::read_to_string(file.path()).unwrap_or_default();
        let mut vec_imports: Vec<String> = Vec::new();

        for line in contents.lines() {
            let trimmed = line.trim();
            for (keyword, index) in &self.keywords {
                if trimmed.starts_with(keyword) {
                    let words: Vec<&str> = trimmed.split_whitespace().collect();
                    if words.len() > *index {
                        let raw_import = words[*index];
                        let import = clean_import(raw_import); 
                        vec_imports.push(import);
                    }
                }
            }
        }
        
        // Store imports to be processed LATER (Step 2)
        self.pending_imports.push((clean_file_path, vec_imports));
    }

    fn connect_edges(&mut self) {
        // We clone pending_imports to iterate safely
        let imports_to_process = self.pending_imports.clone();

        for (source_file, imports) in imports_to_process {
            let source_hash = calculate_hash(&source_file);

            for import in imports {
                let import_path_part = import.replace(".", "/");
                
                // Now we search the COMPLETED list of vertices
                let mut found_target_hash = None;
                
                for (v_hash, v_name) in &self.depgraph.vertices {
                    // Check if the vertex filename contains the import path
                    if v_name.contains(&import_path_part) {
                        found_target_hash = Some(*v_hash);
                        break;
                    }
                }

                if let Some(target_hash) = found_target_hash {
                     self.depgraph.push_edge(source_hash, target_hash);
                }
            }
        }
    }
}