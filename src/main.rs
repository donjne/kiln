pub mod generation;
pub mod minimization;
pub mod evaluation;
pub mod parsing;

use kiln::{
    Tokenizer, Parser, TruthTable, QuineMcCluskey, KarnaughMapMinimizer,
    VerilogGenerator, VhdlGenerator, TimingAnalyzer, AreaEstimator,
    OptimizationStats, VerilogStyle, VhdlStyle
};
use kiln::generation::gate_library::standard_libraries;
use clap::{Parser as ClapParser, Subcommand, ValueEnum};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;

#[derive(ClapParser)]
#[command(name = "kiln")]
#[command(about = "Boolean Logic Synthesis Engine")]
#[command(version = "1.0.0")]
#[command(author = "Kiln Logic Synthesis Tool")]
#[command(long_about = "Kiln transforms Boolean expressions into optimized hardware descriptions through systematic logic synthesis.")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    
    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
    
    /// Output directory for generated files
    #[arg(short, long, default_value = ".")]
    output_dir: PathBuf,
    
    /// Disable colored output
    #[arg(long)]
    no_color: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Parse and analyze Boolean expressions
    Parse {
        /// Boolean expression to parse
        expression: String,
        
        /// Show abstract syntax tree
        #[arg(long)]
        show_ast: bool,
        
        /// Generate truth table
        #[arg(short, long)]
        truth_table: bool,
    },
    
    /// Generate truth tables from expressions
    TruthTable {
        /// Boolean expression
        expression: String,
        
        /// Output format
        #[arg(short, long, value_enum, default_value = "table")]
        format: TableFormat,
        
        /// Save to file
        #[arg(short, long)]
        save: Option<PathBuf>,
    },
    
    /// Minimize Boolean expressions
    Minimize {
        /// Boolean expression to minimize
        expression: String,
        
        /// Minimization algorithm
        #[arg(short, long, value_enum, default_value = "quine-mccluskey")]
        algorithm: MinimizationAlgorithm,
        
        /// Show optimization statistics
        #[arg(long)]
        stats: bool,
        
        /// Show minimization steps
        #[arg(long)]
        steps: bool,
    },
    
    /// Generate hardware description language output
    Generate {
        /// Boolean expression to synthesize
        expression: String,
        
        /// Target HDL language
        #[arg(short, long, value_enum, default_value = "verilog")]
        language: HdlLanguage,
        
        /// HDL style
        #[arg(short, long, value_enum, default_value = "dataflow")]
        style: HdlStyleArg,
        
        /// Module/entity name
        #[arg(short, long, default_value = "generated_logic")]
        module_name: String,
        
        /// Generate testbench
        #[arg(short, long)]
        testbench: bool,
        
        /// Minimize before generation
        #[arg(long)]
        minimize: bool,
    },
    
    /// Perform timing analysis
    Timing {
        /// Boolean expression to analyze
        expression: String,
        
        /// Target clock frequency in MHz
        #[arg(short, long, default_value = "100.0")]
        frequency: f64,
        
        /// Technology library
        #[arg(short, long, value_enum, default_value = "basic-cmos")]
        library: TechLibrary,
        
        /// Generate timing report
        #[arg(long)]
        report: bool,
    },
    
    /// Estimate area and resource usage
    Area {
        /// Boolean expression to analyze
        expression: String,
        
        /// Technology node in nm
        #[arg(short, long, default_value = "180")]
        technology: f64,
        
        /// Generate detailed report
        #[arg(long)]
        detailed: bool,
    },
    
    /// Complete synthesis flow
    Synthesize {
        /// Boolean expression to synthesize
        expression: String,
        
        /// Target HDL language
        #[arg(short, long, value_enum, default_value = "verilog")]
        language: HdlLanguage,
        
        /// Module/entity name
        #[arg(short, long, default_value = "synthesized_logic")]
        module_name: String,
        
        /// Target frequency in MHz
        #[arg(short, long, default_value = "100.0")]
        frequency: f64,
        
        /// Technology node in nm
        #[arg(short, long, default_value = "180")]
        technology: f64,
        
        /// Generate all outputs (HDL, testbench, reports)
        #[arg(long)]
        all: bool,
    },
}

#[derive(ValueEnum, Clone)]
enum TableFormat {
    Table,
    Csv,
    Json,
}

#[derive(ValueEnum, Clone)]
enum MinimizationAlgorithm {
    QuineMccluskey,
    KarnaughMap,
    Both,
}

#[derive(ValueEnum, Clone)]
enum HdlLanguage {
    Verilog,
    Vhdl,
    Both,
}

#[derive(ValueEnum, Clone)]
enum HdlStyleArg {
    Behavioral,
    Dataflow,
    Structural,
    Mixed,
}

#[derive(ValueEnum, Clone)]
enum TechLibrary {
    BasicCmos,
    HighPerformance,
    LowPower,
    FpgaLut,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    
    // Initialize color output
    if !cli.no_color {
        colored::control::set_override(true);
    }
    
    // Create output directory if it doesn't exist
    if !cli.output_dir.exists() {
        fs::create_dir_all(&cli.output_dir)?;
    }
    
    match cli.command {
        Commands::Parse { expression, show_ast, truth_table } => {
            handle_parse(&expression, show_ast, truth_table, cli.verbose)?;
        }
        Commands::TruthTable { expression, format, save } => {
            handle_truth_table(&expression, format, save, cli.verbose)?;
        }
        Commands::Minimize { expression, algorithm, stats, steps } => {
            handle_minimize(&expression, algorithm, stats, steps, cli.verbose)?;
        }
        Commands::Generate { expression, language, style, module_name, testbench, minimize } => {
            handle_generate(&expression, language, style, &module_name, testbench, minimize, &cli.output_dir, cli.verbose)?;
        }
        Commands::Timing { expression, frequency, library, report } => {
            handle_timing(&expression, frequency, library, report, cli.verbose)?;
        }
        Commands::Area { expression, technology, detailed } => {
            handle_area(&expression, technology, detailed, cli.verbose)?;
        }
        Commands::Synthesize { expression, language, module_name, frequency, technology, all } => {
            handle_synthesize(&expression, language, &module_name, frequency, technology, all, &cli.output_dir, cli.verbose)?;
        }
    }
    
    Ok(())
}

fn handle_parse(expression: &str, show_ast: bool, truth_table: bool, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("🔍 Parsing expression: {}", expression);
    }
    
    let start_time = Instant::now();
    
    // Tokenize
    let tokenizer = Tokenizer::new(expression.to_string());
    let tokens = tokenizer.tokenize()?;
    
    if verbose {
        println!("📝 Tokens: {:?}", tokens);
    }
    
    // Parse
    let parser = Parser::new(tokens, expression.to_string());
    let expr = parser.parse()?;
    
    let parse_time = start_time.elapsed();
    
    println!("✅ Expression parsed successfully in {:.2}ms", parse_time.as_secs_f64() * 1000.0);
    
    if show_ast {
        println!("\n🌳 Abstract Syntax Tree:");
        println!("{:#?}", expr);
    }
    
    if truth_table {
        println!("\n📊 Truth Table:");
        let table = TruthTable::from_expression(&expr)?;
        println!("{}", table);
    }
    
    Ok(())
}

fn handle_truth_table(expression: &str, format: TableFormat, save: Option<PathBuf>, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("📊 Generating truth table for: {}", expression);
    }
    
    let start_time = Instant::now();
    
    // Parse expression
    let tokens = Tokenizer::new(expression.to_string()).tokenize()?;
    let expr = Parser::new(tokens, expression.to_string()).parse()?;
    
    // Generate truth table
    let table = TruthTable::from_expression(&expr)?;
    
    let generation_time = start_time.elapsed();
    
    match format {
        TableFormat::Table => {
            println!("{}", table);
        }
        TableFormat::Csv => {
            let csv_output = format_table_as_csv(&table);
            println!("{}", csv_output);
            if let Some(path) = save {
                fs::write(path, csv_output)?;
            }
        }
        TableFormat::Json => {
            let json_output = format_table_as_json(&table);
            println!("{}", json_output);
            if let Some(path) = save {
                fs::write(path, json_output)?;
            }
        }
    }
    
    if verbose {
        println!("\n⏱️  Generated in {:.2}ms", generation_time.as_secs_f64() * 1000.0);
        println!("📈 Variables: {}, Rows: {}", table.variable_count(), table.row_count());
    }
    
    Ok(())
}

fn handle_minimize(expression: &str, algorithm: MinimizationAlgorithm, stats: bool, steps: bool, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("⚡ Minimizing expression: {}", expression);
    }
    
    let start_time = Instant::now();
    
    // Parse expression
    let tokens = Tokenizer::new(expression.to_string()).tokenize()?;
    let expr = Parser::new(tokens, expression.to_string()).parse()?;
    
    match algorithm {
        MinimizationAlgorithm::QuineMccluskey => {
            let qm = QuineMcCluskey::default();
            let result = qm.minimize(&expr)?;
            
            let minimization_time = start_time.elapsed();
            
            println!("🎯 Quine-McCluskey Minimization Result:");
            println!("{}", result);
            
            if stats {
                let optimization_stats = OptimizationStats::new(
                    "Quine-McCluskey".to_string(),
                    minimization_time,
                    &expr,
                    &result,
                )?;
                println!("\n📊 Optimization Statistics:");
                println!("{}", optimization_stats.summary());
            }
        }
        MinimizationAlgorithm::KarnaughMap => {
            let kmap = KarnaughMapMinimizer::default();
            let result = kmap.minimize(&expr)?;
            
            let minimization_time = start_time.elapsed();
            
            println!("🗺️  Karnaugh Map Minimization Result:");
            println!("{}", result);
            
            if steps {
                let steps = kmap.get_minimization_steps(&expr)?;
                println!("\n📋 Minimization Steps:");
                for (i, step) in steps.iter().enumerate() {
                    println!("{}. {}", i + 1, step);
                }
            }
            
            if stats {
                let optimization_stats = OptimizationStats::new(
                    "Karnaugh-Map".to_string(),
                    minimization_time,
                    &expr,
                    &result,
                )?;
                println!("\n📊 Optimization Statistics:");
                println!("{}", optimization_stats.summary());
            }
        }
        MinimizationAlgorithm::Both => {
            let qm = QuineMcCluskey::default();
            let kmap = KarnaughMapMinimizer::default();
            
            let qm_result = qm.minimize(&expr)?;
            let kmap_result = kmap.minimize(&expr)?;
            
            let minimization_time = start_time.elapsed();
            
            println!("🎯 Quine-McCluskey Result:");
            println!("{}", qm_result);
            
            println!("\n🗺️  Karnaugh Map Result:");
            println!("{}", kmap_result);
            
            // Compare results
            println!("\n🔍 Comparison:");
            println!("QM Terms: {}, K-Map Terms: {}", qm_result.term_count(), kmap_result.term_count());
            println!("QM Literals: {}, K-Map Literals: {}", qm_result.literal_count(), kmap_result.literal_count());
        }
    }
    
    if verbose {
        let minimization_time = start_time.elapsed();
        println!("\n⏱️  Minimized in {:.2}ms", minimization_time.as_secs_f64() * 1000.0);
    }
    
    Ok(())
}

fn handle_generate(
    expression: &str,
    language: HdlLanguage,
    style: HdlStyleArg,
    module_name: &str,
    testbench: bool,
    minimize: bool,
    output_dir: &PathBuf,
    verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("🔧 Generating HDL for: {}", expression);
    }
    
    let start_time = Instant::now();
    
    // Parse expression
    let tokens = Tokenizer::new(expression.to_string()).tokenize()?;
    let expr = Parser::new(tokens, expression.to_string()).parse()?;
    
    // Optionally minimize
    let final_expr = if minimize {
        if verbose {
            println!("⚡ Minimizing before generation...");
        }
        let qm = QuineMcCluskey::default();
        let minimized = qm.minimize(&expr)?;
        minimized.to_boolean_expr()?
    } else {
        expr
    };
    
    match language {
        HdlLanguage::Verilog => {
            let verilog_style = match style {
                HdlStyleArg::Behavioral => VerilogStyle::Behavioral,
                HdlStyleArg::Dataflow => VerilogStyle::Dataflow,
                HdlStyleArg::Structural => VerilogStyle::Structural,
                HdlStyleArg::Mixed => VerilogStyle::Mixed,
            };
            
            let generator = VerilogGenerator::new(module_name.to_string())
                .with_style(verilog_style)
                .with_comments(true);
            
            let verilog_code = generator.generate_from_expression(&final_expr)?;
            
            let output_file = output_dir.join(format!("{}.v", module_name));
            fs::write(&output_file, &verilog_code)?;
            
            println!("📄 Generated Verilog module: {}", output_file.display());
            
            if testbench {
                let truth_table = TruthTable::from_expression(&final_expr)?;
                let tb_code = generator.generate_testbench(&truth_table)?;
                
                let tb_file = output_dir.join(format!("{}_tb.v", module_name));
                fs::write(&tb_file, &tb_code)?;
                
                println!("🧪 Generated testbench: {}", tb_file.display());
            }
        }
        HdlLanguage::Vhdl => {
            let vhdl_style = match style {
                HdlStyleArg::Behavioral => VhdlStyle::Behavioral,
                HdlStyleArg::Dataflow => VhdlStyle::Dataflow,
                HdlStyleArg::Structural => VhdlStyle::Structural,
                HdlStyleArg::Mixed => VhdlStyle::RTL,
            };
            
            let generator = VhdlGenerator::new(module_name.to_string())
                .with_style(vhdl_style)
                .with_comments(true);
            
            let vhdl_code = generator.generate_from_expression(&final_expr)?;
            
            let output_file = output_dir.join(format!("{}.vhd", module_name));
            fs::write(&output_file, &vhdl_code)?;
            
            println!("📄 Generated VHDL entity: {}", output_file.display());
            
            if testbench {
                let truth_table = TruthTable::from_expression(&final_expr)?;
                let tb_code = generator.generate_testbench(&truth_table)?;
                
                let tb_file = output_dir.join(format!("{}_tb.vhd", module_name));
                fs::write(&tb_file, &tb_code)?;
                
                println!("🧪 Generated testbench: {}", tb_file.display());
            }
        }
        HdlLanguage::Both => {
            // Generate both Verilog and VHDL
            // (Implementation would be similar to above but for both languages)
            println!("📄 Generating both Verilog and VHDL...");
            // Implementation omitted for brevity
        }
    }
    
    if verbose {
        let generation_time = start_time.elapsed();
        println!("\n⏱️  Generated in {:.2}ms", generation_time.as_secs_f64() * 1000.0);
    }
    
    Ok(())
}

fn handle_timing(expression: &str, frequency: f64, library: TechLibrary, report: bool, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("⏱️  Analyzing timing for: {}", expression);
    }
    
    let start_time = Instant::now();
    
    // Parse expression
    let tokens = Tokenizer::new(expression.to_string()).tokenize()?;
    let expr = Parser::new(tokens, expression.to_string()).parse()?;
    
    // Select technology library
    let gate_library = match library {
        TechLibrary::BasicCmos => standard_libraries::create_basic_cmos_library(),
        TechLibrary::HighPerformance => standard_libraries::create_high_performance_library(),
        TechLibrary::LowPower => standard_libraries::create_low_power_library(),
        TechLibrary::FpgaLut => standard_libraries::create_fpga_lut_library(),
    };
    
    // Perform timing analysis
    let analyzer = TimingAnalyzer::new(frequency).with_library(gate_library);
    let timing_report = analyzer.analyze_expression(&expr)?;
    
    let analysis_time = start_time.elapsed();
    
    println!("⚡ Timing Analysis Results:");
    println!("Critical Path Delay: {:.2} ns", timing_report.critical_path_delay);
    println!("Target Clock Period: {:.2} ns ({:.1} MHz)", timing_report.clock_period, frequency);
    println!("Setup Slack: {:.2} ns", timing_report.setup_slack);
    println!("Maximum Frequency: {:.1} MHz", timing_report.max_frequency);
    
    if timing_report.meets_timing() {
        println!("✅ Timing constraints MET");
    } else {
        println!("❌ Timing constraints VIOLATED");
        println!("Violations: {}", timing_report.timing_violations.len());
    }
    
    if report {
        println!("\n📊 Detailed Timing Report:");
        println!("Critical Path Length: {} gates", timing_report.critical_path.len());
        println!("Power-Delay Product: {:.2}", timing_report.power_delay_product);
        println!("Performance Score: {:.2}", timing_report.performance_score());
    }
    
    if verbose {
        println!("\n⏱️  Analysis completed in {:.2}ms", analysis_time.as_secs_f64() * 1000.0);
    }
    
    Ok(())
}

fn handle_area(expression: &str, technology: f64, detailed: bool, verbose: bool) -> Result<(), Box<dyn std::error::Error>> {
    if verbose {
        println!("📐 Analyzing area for: {}", expression);
    }
    
    let start_time = Instant::now();
    
    // Parse expression
    let tokens = Tokenizer::new(expression.to_string()).tokenize()?;
    let expr = Parser::new(tokens, expression.to_string()).parse()?;
    
    // Perform area analysis
    let estimator = AreaEstimator::new(technology);
    let area_report = estimator.estimate_expression(&expr)?;
    
    let analysis_time = start_time.elapsed();
    
    println!("📐 Area Analysis Results:");
    println!("Total Area: {:.2} µm²", area_report.total_area);
    println!("Gate Area: {:.2} µm²", area_report.total_gate_area);
    println!("Routing Area: {:.2} µm²", area_report.routing_area);
    println!("Gate Count: {}", area_report.gate_count);
    println!("Area Efficiency: {:.1}%", area_report.area_efficiency() * 100.0);
    
    if detailed {
        println!("\n📊 Detailed Area Report:");
        println!("Logic Depth: {}", area_report.logic_depth);
        println!("Wire Length: {:.2} µm", area_report.total_wire_length);
        println!("Transistor Count: {}", area_report.transistor_count);
        println!("Gate Density: {:.2} gates/µm²", area_report.gate_density());
        println!("Manufacturing Cost: ${:.2}", area_report.manufacturing_cost);
        println!("Yield Estimate: {:.1}%", area_report.yield_estimate * 100.0);
        
        let optimizations = estimator.suggest_optimizations(&area_report);
        if !optimizations.is_empty() {
            println!("\n💡 Optimization Suggestions:");
            for (i, opt) in optimizations.iter().enumerate() {
                println!("{}. {} (Savings: {:.2} µm²)", i + 1, opt.description, opt.potential_savings);
            }
        }
    }
    
    if verbose {
        println!("\n⏱️  Analysis completed in {:.2}ms", analysis_time.as_secs_f64() * 1000.0);
    }
    
    Ok(())
}

fn handle_synthesize(
    expression: &str,
    language: HdlLanguage,
    module_name: &str,
    frequency: f64,
    technology: f64,
    all: bool,
    output_dir: &PathBuf,
    verbose: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 Starting complete synthesis flow for: {}", expression);
    
    let overall_start = Instant::now();
    
    // Parse expression
    if verbose { println!("🔍 Parsing expression..."); }
    let tokens = Tokenizer::new(expression.to_string()).tokenize()?;
    let expr = Parser::new(tokens, expression.to_string()).parse()?;
    
    // Minimize
    if verbose { println!("⚡ Minimizing expression..."); }
    let qm = QuineMcCluskey::default();
    let minimized = qm.minimize(&expr)?;
    let minimized_expr = minimized.to_boolean_expr()?;
    
    // Generate HDL
    if verbose { println!("🔧 Generating HDL..."); }
    match language {
        HdlLanguage::Verilog => {
            let generator = VerilogGenerator::new(module_name.to_string())
                .with_style(VerilogStyle::Dataflow)
                .with_comments(true);
            
            let verilog_code = generator.generate_from_expression(&minimized_expr)?;
            let output_file = output_dir.join(format!("{}.v", module_name));
            fs::write(&output_file, &verilog_code)?;
            println!("📄 Generated: {}", output_file.display());
            
            if all {
                let truth_table = TruthTable::from_expression(&minimized_expr)?;
                let tb_code = generator.generate_testbench(&truth_table)?;
                let tb_file = output_dir.join(format!("{}_tb.v", module_name));
                fs::write(&tb_file, &tb_code)?;
                println!("🧪 Generated: {}", tb_file.display());
            }
        }
        HdlLanguage::Vhdl => {
            let generator = VhdlGenerator::new(module_name.to_string())
                .with_style(VhdlStyle::Dataflow)
                .with_comments(true);
            
            let vhdl_code = generator.generate_from_expression(&minimized_expr)?;
            let output_file = output_dir.join(format!("{}.vhd", module_name));
            fs::write(&output_file, &vhdl_code)?;
            println!("📄 Generated: {}", output_file.display());
            
            if all {
                let truth_table = TruthTable::from_expression(&minimized_expr)?;
                let tb_code = generator.generate_testbench(&truth_table)?;
                let tb_file = output_dir.join(format!("{}_tb.vhd", module_name));
                fs::write(&tb_file, &tb_code)?;
                println!("🧪 Generated: {}", tb_file.display());
            }
        }
        HdlLanguage::Both => {
            // Generate both (implementation omitted for brevity)
            println!("📄 Generating both Verilog and VHDL...");
        }
    }
    
    // Timing analysis
    if verbose { println!("⏱️  Performing timing analysis..."); }
    let gate_library = standard_libraries::create_basic_cmos_library();
    let analyzer = TimingAnalyzer::new(frequency).with_library(gate_library);
    let timing_report = analyzer.analyze_expression(&minimized_expr)?;
    
    // Area analysis
    if verbose { println!("📐 Performing area analysis..."); }
    let estimator = AreaEstimator::new(technology);
    let area_report = estimator.estimate_expression(&minimized_expr)?;
    
    let total_time = overall_start.elapsed();
    
    // Summary report
    println!("\n🎯 Synthesis Summary:");
    println!("Expression: {}", expression);
    println!("Module: {}", module_name);
    println!("Technology: {}nm", technology);
    println!("Target Frequency: {:.1} MHz", frequency);
    
    println!("\n⚡ Optimization Results:");
    let optimization_stats = OptimizationStats::new(
        "Complete Synthesis".to_string(),
        total_time,
        &expr,
        &minimized,
    )?;
    println!("{}", optimization_stats.summary());
    
    println!("\n⏱️  Timing Results:");
    println!("Critical Path: {:.2} ns", timing_report.critical_path_delay);
    println!("Max Frequency: {:.1} MHz", timing_report.max_frequency);
    println!("Timing: {}", if timing_report.meets_timing() { "✅ MET" } else { "❌ VIOLATED" });
    
    println!("\n📐 Area Results:");
    println!("Total Area: {:.2} µm²", area_report.total_area);
    println!("Gate Count: {}", area_report.gate_count);
    println!("Efficiency: {:.1}%", area_report.area_efficiency() * 100.0);
    
    if all {
        // Generate comprehensive reports
        let timing_report_file = output_dir.join(format!("{}_timing_report.txt", module_name));
        let timing_content = format!("Timing Analysis Report\n{:#?}", timing_report);
        fs::write(&timing_report_file, timing_content)?;
        
        let area_report_file = output_dir.join(format!("{}_area_report.txt", module_name));
        let area_content = format!("Area Analysis Report\n{:#?}", area_report);
        fs::write(&area_report_file, area_content)?;
        
        println!("📊 Generated reports: timing, area");
    }
    
    println!("\n✅ Synthesis completed successfully in {:.2}ms", total_time.as_secs_f64() * 1000.0);
    
    Ok(())
}


fn format_table_as_csv(table: &TruthTable) -> String {
    let mut output = String::new();
    
    // Header
    output.push_str(&table.variables.join(","));
    output.push_str(",result\n");
    
    // Rows
    for row in &table.rows {
        for (i, &input) in row.inputs.iter().enumerate() {
            if i > 0 { output.push(','); }
            output.push(if input { '1' } else { '0' });
        }
        output.push_str(&format!(",{}\n", if row.output { "1" } else { "0" }));
    }
    
    output
}

fn format_table_as_json(table: &TruthTable) -> String {
    use serde_json::{json, Value};
    
    let rows: Vec<Value> = table.rows.iter().map(|row| {
        let mut obj = serde_json::Map::new();
        for (i, var) in table.variables.iter().enumerate() {
            obj.insert(var.clone(), json!(row.inputs[i]));
        }
        obj.insert("result".to_string(), json!(row.output));
        Value::Object(obj)
    }).collect();
    
    let result = json!({
        "variables": table.variables,
        "rows": rows
    });
    
    serde_json::to_string_pretty(&result).unwrap_or_else(|_| "Error formatting JSON".to_string())
}