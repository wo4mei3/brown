use brown::Compiler;
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <source.brown> [-o output.c]", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = if args.len() > 3 && args[2] == "-o" {
        args[3].clone()
    } else {
        input_file.replace(".brown", ".c")
    };

    // Read source file
    let source = match fs::read_to_string(input_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            std::process::exit(1);
        }
    };

    // Compile
    let compiler = Compiler::new(source);
    match compiler.compile() {
        Ok(c_code) => {
            // Write output file
            if let Err(e) = fs::write(&output_file, &c_code) {
                eprintln!("Error writing file: {}", e);
                std::process::exit(1);
            }
            println!("Compilation successful! Output: {}", output_file);
        }
        Err(e) => {
            eprintln!("Compilation error: {}", e);
            std::process::exit(1);
        }
    }
}
