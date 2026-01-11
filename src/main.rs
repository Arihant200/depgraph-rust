use clap::Parser;
use anyhow::Result;
mod parser;
mod graph;

use crate::parser::ParserStruct;

#[derive(Parser)]
struct Cli {
    /// The path to the project to analyze
    #[clap(short, long)]
    input: std::path::PathBuf,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // 1. Initialize Parser for Python files
    let mut parser = ParserStruct::new("py".to_string());
    
    // 2. Load Python Import Rules (Hardcoded for convenience)
    // This tells the parser to look for "import [name]" and "from [name]"
    println!("--> ⚙️  Loading Python import rules...");
    parser.add_rule("import".to_string(), 1);
    parser.add_rule("from".to_string(), 1);

    println!("--> 🔍 Analyzing directory: {:?}", cli.input);

    // 3. Parse the files
    if let Err(e) = parser.extract_files(&cli.input) {
        eprintln!("❌ Error reading files: {}", e);
        return Ok(());
    }

    println!("--> ✅ Graph construction complete.");
    println!("    - Vertices: {}", parser.depgraph.vertices.len());

    // 4. Cycle Detection
    println!("--> 🔄 Checking for circular dependencies...");
    let cycles = parser.depgraph.detect_cycles();

    if cycles.is_empty() {
        println!("    ✅ No circular dependencies found. Architecture is clean.");
    } else {
        println!("    ⚠️  CRITICAL: Found {} circular dependencies!", cycles.len());
        for (i, cycle) in cycles.iter().enumerate() {
             // Print the cycle path using IDs
             println!("       Cycle #{}: {:?}", i + 1, cycle);
        }
    }

    // 5. Generate DOT Visualization
    println!("--> 📊 Generating DOT file...");
    let dot_output = parser.depgraph.generate_dot();
    
    // Save to "graph.dot"
    match std::fs::write("graph.dot", dot_output) {
        Ok(_) => println!("    ✅ Saved graph to 'graph.dot'"),
        Err(e) => eprintln!("    ❌ Failed to save DOT file: {}", e),
    }

    Ok(())
}