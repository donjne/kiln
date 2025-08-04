use crate::generation::{GenerationError, GenerationResult};
use crate::parsing::BooleanExpr;
use crate::minimization::CanonicalExpression;
use crate::evaluation::TruthTable;

/// VHDL code generator
#[derive(Debug)]
pub struct VhdlGenerator {
    pub entity_name: String,
    pub architecture_name: String,
    pub library_declarations: Vec<String>,
    pub generate_comments: bool,
    pub target_style: VhdlStyle,
    pub signal_naming_prefix: String,
    pub use_ieee_packages: bool,
    pub generate_type_declarations: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VhdlStyle {
    Behavioral,     // Using process statements
    Dataflow,       // Using concurrent signal assignments
    Structural,     // Using component instantiations
    RTL,            // Register Transfer Level
}

impl std::fmt::Display for VhdlStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VhdlStyle::Behavioral => write!(f, "behavioral"),
            VhdlStyle::Dataflow => write!(f, "dataflow"),
            VhdlStyle::Structural => write!(f, "structural"),
            VhdlStyle::RTL => write!(f, "rtl"),
        }
    }
}

impl Default for VhdlGenerator {
    fn default() -> Self {
        Self {
            entity_name: "generated_logic".to_string(),
            architecture_name: "behavioral".to_string(),
            library_declarations: vec![
                "IEEE".to_string(),
                "IEEE.STD_LOGIC_1164".to_string(),
                "IEEE.NUMERIC_STD".to_string(),
            ],
            generate_comments: true,
            target_style: VhdlStyle::Dataflow,
            signal_naming_prefix: "sig_".to_string(),
            use_ieee_packages: true,
            generate_type_declarations: false,
        }
    }
}

impl VhdlGenerator {
    pub fn new(entity_name: String) -> Self {
        Self {
            entity_name: sanitize_vhdl_identifier(&entity_name),
            architecture_name: "rtl".to_string(),
            ..Default::default()
        }
    }

    pub fn with_style(mut self, style: VhdlStyle) -> Self {
        self.target_style = style;
        self.architecture_name = match style {
            VhdlStyle::Behavioral => "behavioral".to_string(),
            VhdlStyle::Dataflow => "dataflow".to_string(),
            VhdlStyle::Structural => "structural".to_string(),
            VhdlStyle::RTL => "rtl".to_string(),
        };
        self
    }

    pub fn with_comments(mut self, enable: bool) -> Self {
        self.generate_comments = enable;
        self
    }

    pub fn with_libraries(mut self, libraries: Vec<String>) -> Self {
        self.library_declarations = libraries;
        self
    }

    /// Generate VHDL from Boolean expression
    pub fn generate_from_expression(&self, expr: &BooleanExpr) -> GenerationResult<String> {
        let truth_table = TruthTable::from_expression(expr)
            .map_err(|e| GenerationError::synthesis_target_mismatch(
                "BooleanExpr".to_string(),
                "VHDL".to_string(),
                vec!["TruthTable".to_string(), "Logic optimization".to_string()],
                format!("Expression evaluation failed: {}", e),
            ))?;

        self.generate_from_truth_table(&truth_table)
    }

    /// Generate VHDL from canonical expression
    pub fn generate_from_canonical(&self, canonical: &CanonicalExpression) -> GenerationResult<String> {
        let expr = canonical.to_boolean_expr()
            .map_err(|e| GenerationError::synthesis_target_mismatch(
                "CanonicalExpression".to_string(),
                "VHDL".to_string(),
                vec!["BooleanExpr".to_string()],
                format!("Canonical conversion failed: {}", e),
            ))?;

        self.generate_from_expression(&expr)
    }

    /// Generate VHDL from truth table
    pub fn generate_from_truth_table(&self, truth_table: &TruthTable) -> GenerationResult<String> {
        let mut code = String::new();

        // File header
        if self.generate_comments {
            code.push_str(&self.generate_file_header());
        }

        // Library declarations
        code.push_str(&self.generate_library_declarations());

        // Entity declaration
        code.push_str(&self.generate_entity_declaration(&truth_table.variables)?);

        // Architecture declaration and body
        code.push_str(&self.generate_architecture_header());
        
        match self.target_style {
            VhdlStyle::Behavioral => {
                code.push_str(&self.generate_behavioral_implementation(truth_table)?);
            }
            VhdlStyle::Dataflow => {
                code.push_str(&self.generate_dataflow_implementation(truth_table)?);
            }
            VhdlStyle::Structural => {
                code.push_str(&self.generate_structural_implementation(truth_table)?);
            }
            VhdlStyle::RTL => {
                code.push_str(&self.generate_rtl_implementation(truth_table)?);
            }
        }

        // Architecture end
        code.push_str(&format!("end architecture {};\n", self.architecture_name));

        Ok(code)
    }

    fn generate_file_header(&self) -> String {
        format!(
            "--------------------------------------------------------------------------------\n\
             -- VHDL Generated by Kiln Logic Synthesis Tool\n\
             -- Entity: {}\n\
             -- Architecture: {}\n\
             -- Style: {:?}\n\
             -- Generated on: {}\n\
             --------------------------------------------------------------------------------\n\n",
            self.entity_name,
            self.architecture_name,
            self.target_style,
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC")
        )
    }

    fn generate_library_declarations(&self) -> String {
        let mut decl = String::new();
        
        if self.use_ieee_packages {
            decl.push_str("library IEEE;\n");
            decl.push_str("use IEEE.STD_LOGIC_1164.ALL;\n");
            
            if self.library_declarations.contains(&"IEEE.NUMERIC_STD".to_string()) {
                decl.push_str("use IEEE.NUMERIC_STD.ALL;\n");
            }
            
            if self.library_declarations.contains(&"IEEE.STD_LOGIC_ARITH".to_string()) {
                decl.push_str("use IEEE.STD_LOGIC_ARITH.ALL;\n");
            }
        }

        for lib in &self.library_declarations {
            if !lib.starts_with("IEEE") {
                decl.push_str(&format!("library {};\n", lib));
            }
        }

        decl.push_str("\n");
        decl
    }

    fn generate_entity_declaration(&self, variables: &[String]) -> GenerationResult<String> {
        if variables.is_empty() {
            return Err(GenerationError::invalid_module_name(
                self.entity_name.clone(),
                "Entity cannot have zero ports".to_string(),
                None,
                "VHDL entity declaration".to_string(),
            ));
        }

        let mut decl = format!("entity {} is\n", self.entity_name);
        decl.push_str("    port (\n");

        // Input port declarations
        for (i, var) in variables.iter().enumerate() {
            let sanitized_var = sanitize_vhdl_identifier(var);
            let comma = if i == variables.len() - 1 { ";" } else { ";" };
            decl.push_str(&format!("        {} : in  STD_LOGIC{}\n", sanitized_var, comma));
        }

        // Output port declaration
        decl.push_str("        result : out STD_LOGIC\n");
        decl.push_str("    );\n");
        decl.push_str(&format!("end entity {};\n\n", self.entity_name));

        Ok(decl)
    }

    fn generate_architecture_header(&self) -> String {
        let mut header = format!("architecture {} of {} is\n", self.architecture_name, self.entity_name);
        
        if self.generate_comments {
            header.push_str(&format!("    -- Architecture: {} implementation\n", self.target_style));
        }

        // Signal declarations would go here for structural implementations
        match self.target_style {
            VhdlStyle::Structural => {
                header.push_str("    -- Internal signal declarations\n");
                header.push_str("    -- (signals will be declared as needed)\n\n");
            }
            _ => {
                header.push_str("\n");
            }
        }

        header.push_str("begin\n\n");
        header
    }

    fn generate_behavioral_implementation(&self, truth_table: &TruthTable) -> GenerationResult<String> {
        let mut code = String::new();

        if self.generate_comments {
            code.push_str("    -- Behavioral implementation using process\n");
        }

        let input_vars: Vec<String> = truth_table.variables.iter()
            .map(|v| sanitize_vhdl_identifier(v))
            .collect();

        // Process sensitivity list
        code.push_str(&format!("    logic_process : process({})\n", input_vars.join(", ")));
        code.push_str("    begin\n");

        // Generate if-elsif-else structure
        let mut first_condition = true;
        for row in &truth_table.rows {
            let mut conditions = Vec::new();
            for (i, &input_val) in row.inputs.iter().enumerate() {
                let var_name = &input_vars[i];
                if input_val {
                    conditions.push(format!("{} = '1'", var_name));
                } else {
                    conditions.push(format!("{} = '0'", var_name));
                }
            }

            let condition_str = conditions.join(" and ");
            let keyword = if first_condition { "if" } else { "elsif" };
            
            code.push_str(&format!("        {} {} then\n", keyword, condition_str));
            code.push_str(&format!("            result <= '{}';\n", if row.output { "1" } else { "0" }));
            
            first_condition = false;
        }

        code.push_str("        else\n");
        code.push_str("            result <= '0';  -- Default case\n");
        code.push_str("        end if;\n");
        code.push_str("    end process logic_process;\n\n");

        Ok(code)
    }

    fn generate_dataflow_implementation(&self, truth_table: &TruthTable) -> GenerationResult<String> {
        let mut code = String::new();

        if self.generate_comments {
            code.push_str("    -- Dataflow implementation using concurrent assignment\n");
        }

        // Convert truth table to sum-of-products form
        let minterms = truth_table.get_minterms();
        
        if minterms.is_empty() {
            code.push_str("    result <= '0';\n\n");
            return Ok(code);
        }

        let input_vars: Vec<String> = truth_table.variables.iter()
            .map(|v| sanitize_vhdl_identifier(v))
            .collect();

        let mut terms = Vec::new();
        for minterm in minterms {
            let mut term_parts = Vec::new();
            for (i, &input_val) in minterm.inputs.iter().enumerate() {
                let var_name = &input_vars[i];
                if input_val {
                    term_parts.push(format!("{}", var_name));
                } else {
                    term_parts.push(format!("(not {})", var_name));
                }
            }
            
            if term_parts.len() == 1 {
                terms.push(term_parts[0].clone());
            } else {
                terms.push(format!("({})", term_parts.join(" and ")));
            }
        }

        if terms.len() == 1 {
            code.push_str(&format!("    result <= {};\n\n", terms[0]));
        } else {
            // Multi-line assignment for readability
            code.push_str("    result <= ");
            for (i, term) in terms.iter().enumerate() {
                if i == 0 {
                    code.push_str(&format!("{}", term));
                } else if i == terms.len() - 1 {
                    code.push_str(&format!(" or\n              {};\n\n", term));
                } else {
                    code.push_str(&format!(" or\n              {}", term));
                }
            }
            
            // Handle single term case
            if terms.len() == 1 {
                code.push_str(";\n\n");
            }
        }

        Ok(code)
    }

    fn generate_structural_implementation(&self, truth_table: &TruthTable) -> GenerationResult<String> {
        let mut code = String::new();

        if self.generate_comments {
            code.push_str("    -- Structural implementation using component instantiation\n");
            code.push_str("    -- Note: This is a simplified structural implementation\n");
        }

        // For a complete structural implementation, we would need:
        // 1. Component declarations for basic gates
        // 2. Signal declarations for internal connections
        // 3. Gate instantiations with proper port mapping

        code.push_str("    -- Component declarations\n");
        code.push_str("    component AND_GATE\n");
        code.push_str("        port (\n");
        code.push_str("            A, B : in  STD_LOGIC;\n");
        code.push_str("            Y    : out STD_LOGIC\n");
        code.push_str("        );\n");
        code.push_str("    end component;\n\n");

        code.push_str("    component OR_GATE\n");
        code.push_str("        port (\n");
        code.push_str("            A, B : in  STD_LOGIC;\n");
        code.push_str("            Y    : out STD_LOGIC\n");
        code.push_str("        );\n");
        code.push_str("    end component;\n\n");

        code.push_str("    component NOT_GATE\n");
        code.push_str("        port (\n");
        code.push_str("            A : in  STD_LOGIC;\n");
        code.push_str("            Y : out STD_LOGIC\n");
        code.push_str("        );\n");
        code.push_str("    end component;\n\n");

        // Signal declarations for intermediate nets
        let minterms = truth_table.get_minterms();
        if minterms.len() > 1 {
            for i in 0..minterms.len() {
                code.push_str(&format!("    signal {}{} : STD_LOGIC;\n", self.signal_naming_prefix, i));
            }
            code.push_str("\n");
        }

        // Simplified gate instantiations
        // In practice, this would involve complex logic synthesis
        code.push_str("    -- Gate instantiations\n");
        code.push_str("    -- (Simplified implementation - full structural synthesis requires\n");
        code.push_str("    --  complex algorithms for optimal gate mapping)\n\n");

        // Fall back to dataflow for actual implementation
        code.push_str(&self.generate_dataflow_implementation(truth_table)?);

        Ok(code)
    }

    fn generate_rtl_implementation(&self, truth_table: &TruthTable) -> GenerationResult<String> {
        let mut code = String::new();

        if self.generate_comments {
            code.push_str("    -- RTL implementation with registered output\n");
        }

        code.push_str("    rtl_process : process(clk, rst)\n");
        code.push_str("    begin\n");
        code.push_str("        if rst = '1' then\n");
        code.push_str("            result <= '0';\n");
        code.push_str("        elsif rising_edge(clk) then\n");

        // Generate the combinational logic within the clocked process
        let input_vars: Vec<String> = truth_table.variables.iter()
            .map(|v| sanitize_vhdl_identifier(v))
            .collect();

        // Use case statement for RTL implementation
        if input_vars.len() == 1 {
            code.push_str(&format!("            case {} is\n", input_vars[0]));
            code.push_str("                when '0' =>\n");
            let output_for_0 = truth_table.rows.iter()
                .find(|row| !row.inputs[0])
                .map(|row| row.output)
                .unwrap_or(false);
            code.push_str(&format!("                    result <= '{}';\n", if output_for_0 { "1" } else { "0" }));
            
            code.push_str("                when '1' =>\n");
            let output_for_1 = truth_table.rows.iter()
                .find(|row| row.inputs[0])
                .map(|row| row.output)
                .unwrap_or(false);
            code.push_str(&format!("                    result <= '{}';\n", if output_for_1 { "1" } else { "0" }));
            
            code.push_str("                when others =>\n");
            code.push_str("                    result <= '0';\n");
            code.push_str("            end case;\n");
        } else {
            // For multiple inputs, use if-elsif structure
            let mut first_condition = true;
            for row in &truth_table.rows {
                let mut conditions = Vec::new();
                for (i, &input_val) in row.inputs.iter().enumerate() {
                    let var_name = &input_vars[i];
                    if input_val {
                        conditions.push(format!("{} = '1'", var_name));
                    } else {
                        conditions.push(format!("{} = '0'", var_name));
                    }
                }

                let condition_str = conditions.join(" and ");
                let keyword = if first_condition { "if" } else { "elsif" };
                
                code.push_str(&format!("            {} {} then\n", keyword, condition_str));
                code.push_str(&format!("                result <= '{}';\n", if row.output { "1" } else { "0" }));
                
                first_condition = false;
            }

            code.push_str("            else\n");
            code.push_str("                result <= '0';\n");
            code.push_str("            end if;\n");
        }

        code.push_str("        end if;\n");
        code.push_str("    end process rtl_process;\n\n");

        Ok(code)
    }

    /// Generate VHDL testbench
    pub fn generate_testbench(&self, truth_table: &TruthTable) -> GenerationResult<String> {
        let mut tb = String::new();

        if self.generate_comments {
            tb.push_str(&format!(
                "--------------------------------------------------------------------------------\n\
                 -- Testbench for entity {}\n\
                 -- Generated by Kiln Logic Synthesis Tool\n\
                 --------------------------------------------------------------------------------\n\n"
                , self.entity_name
            ));
        }

        // Library declarations
        tb.push_str(&self.generate_library_declarations());

        // Testbench entity (no ports)
        tb.push_str(&format!("entity {}_tb is\n", self.entity_name));
        tb.push_str(&format!("end entity {}_tb;\n\n", self.entity_name));

        // Testbench architecture
        tb.push_str(&format!("architecture behavioral of {}_tb is\n\n", self.entity_name));

        // Component declaration for DUT
        tb.push_str("    -- Component declaration for Device Under Test\n");
        tb.push_str(&format!("    component {}\n", self.entity_name));
        tb.push_str("        port (\n");
        for var in &truth_table.variables {
            tb.push_str(&format!("            {} : in  STD_LOGIC;\n", sanitize_vhdl_identifier(var)));
        }
        tb.push_str("            result : out STD_LOGIC\n");
        tb.push_str("        );\n");
        tb.push_str("    end component;\n\n");

        // Signal declarations
        tb.push_str("    -- Test signals\n");
        for var in &truth_table.variables {
            tb.push_str(&format!("    signal {} : STD_LOGIC := '0';\n", sanitize_vhdl_identifier(var)));
        }
        tb.push_str("    signal result : STD_LOGIC;\n");
        tb.push_str("    signal clk : STD_LOGIC := '0';\n");
        tb.push_str("    signal rst : STD_LOGIC := '1';\n\n");

        // Constants
        tb.push_str("    -- Clock period definition\n");
        tb.push_str("    constant CLK_PERIOD : time := 10 ns;\n\n");

        tb.push_str("begin\n\n");

        // DUT instantiation
        tb.push_str("    -- Device Under Test instantiation\n");
        tb.push_str(&format!("    dut : {}\n", self.entity_name));
        tb.push_str("        port map (\n");
        for var in &truth_table.variables {
            let sanitized_var = sanitize_vhdl_identifier(var);
            tb.push_str(&format!("            {} => {},\n", sanitized_var, sanitized_var));
        }
        tb.push_str("            result => result\n");
        tb.push_str("        );\n\n");

        // Clock process
        tb.push_str("    -- Clock generation process\n");
        tb.push_str("    clk_process : process\n");
        tb.push_str("    begin\n");
        tb.push_str("        clk <= '0';\n");
        tb.push_str("        wait for CLK_PERIOD / 2;\n");
        tb.push_str("        clk <= '1';\n");
        tb.push_str("        wait for CLK_PERIOD / 2;\n");
        tb.push_str("    end process clk_process;\n\n");

        // Stimulus process
        tb.push_str("    -- Stimulus process\n");
        tb.push_str("    stim_process : process\n");
        tb.push_str("    begin\n");
        tb.push_str("        -- Reset phase\n");
        tb.push_str("        rst <= '1';\n");
        tb.push_str("        wait for CLK_PERIOD * 2;\n");
        tb.push_str("        rst <= '0';\n");
        tb.push_str("        wait for CLK_PERIOD;\n\n");

        // Test all combinations
        for (test_num, row) in truth_table.rows.iter().enumerate() {
            tb.push_str(&format!("        -- Test case {}\n", test_num));
            
            for (i, &input_val) in row.inputs.iter().enumerate() {
                tb.push_str(&format!("        {} <= '{}';\n", 
                    sanitize_vhdl_identifier(&truth_table.variables[i]),
                    if input_val { "1" } else { "0" }
                ));
            }
            
            tb.push_str("        wait for CLK_PERIOD;\n");
            tb.push_str(&format!("        assert result = '{}'\n", if row.output { "1" } else { "0" }));
            
            let input_str: String = row.inputs.iter()
                .map(|&b| if b { "1" } else { "0" })
                .collect();
            
            tb.push_str(&format!(
                "            report \"Test case {} failed: input {}, expected {}, got \" & std_logic'image(result)\n",
                test_num, input_str, if row.output { "1" } else { "0" }
            ));
            tb.push_str("            severity error;\n\n");
        }

        tb.push_str("        report \"Testbench completed successfully\";\n");
        tb.push_str("        wait;\n");
        tb.push_str("    end process stim_process;\n\n");

        tb.push_str("end architecture behavioral;\n");

        Ok(tb)
    }

    /// Generate synthesis constraints for VHDL
    pub fn generate_synthesis_constraints(&self, target_frequency: f64) -> String {
        let mut constraints = String::new();
        
        constraints.push_str(&format!(
            "# Synthesis constraints for entity {}\n\
             # Target frequency: {:.2} MHz\n\
             # Generated by Kiln Logic Synthesis Tool\n\n",
            self.entity_name, target_frequency
        ));

        let period = 1000.0 / target_frequency; // Convert to ns
        constraints.push_str(&format!("# Clock constraints\n"));
        constraints.push_str(&format!("create_clock -name sys_clk -period {:.2} [get_ports clk]\n", period));
        constraints.push_str("set_clock_uncertainty 0.1 [get_clocks sys_clk]\n\n");

        constraints.push_str("# I/O constraints\n");
        constraints.push_str("set_input_delay 1.0 -clock sys_clk [all_inputs]\n");
        constraints.push_str("set_output_delay 1.0 -clock sys_clk [all_outputs]\n\n");

        constraints.push_str("# Design constraints\n");
        constraints.push_str("set_max_fanout 16 [current_design]\n");
        constraints.push_str("set_max_transition 0.5 [current_design]\n");

        constraints
    }
}

/// Sanitize VHDL identifiers to ensure they're valid
fn sanitize_vhdl_identifier(name: &str) -> String {
    let mut sanitized = String::new();
    let mut first_char = true;

    // VHDL reserved words to avoid
    let reserved_words = vec![
        "abs", "access", "after", "alias", "all", "and", "architecture", "array",
        "assert", "attribute", "begin", "block", "body", "buffer", "bus", "case",
        "component", "configuration", "constant", "disconnect", "downto", "else",
        "elsif", "end", "entity", "exit", "file", "for", "function", "generate",
        "generic", "group", "guarded", "if", "impure", "in", "inertial", "inout",
        "is", "label", "library", "linkage", "literal", "loop", "map", "mod",
        "nand", "new", "next", "nor", "not", "null", "of", "on", "open", "or",
        "others", "out", "package", "port", "postponed", "procedure", "process",
        "pure", "range", "record", "register", "reject", "rem", "report", "return",
        "rol", "ror", "select", "severity", "signal", "shared", "sla", "sll",
        "sra", "srl", "subtype", "then", "to", "transport", "type", "unaffected",
        "units", "until", "use", "variable", "wait", "when", "while", "with",
        "xnor", "xor"
    ];

    for ch in name.chars() {
        if first_char {
            if ch.is_alphabetic() {
                sanitized.push(ch.to_ascii_lowercase());
            } else if ch.is_ascii_digit() {
                sanitized.push_str("sig_");
                sanitized.push(ch);
            } else {
                sanitized.push_str("sig_");
            }
            first_char = false;
        } else if ch.is_alphanumeric() || ch == '_' {
            sanitized.push(ch.to_ascii_lowercase());
        } else {
            sanitized.push('_');
        }
    }

    if sanitized.is_empty() {
        sanitized = "signal".to_string();
    }

    // Check if it's a reserved word
    if reserved_words.contains(&sanitized.as_str()) {
        sanitized = format!("{}_sig", sanitized);
    }

    sanitized
}

/// VHDL code formatting utilities
pub mod formatting {
    pub fn format_vhdl_code(code: &str) -> String {
        let mut formatted = String::new();
        let mut indent_level: usize = 0;
        let indent_size = 4;

        for line in code.lines() {
            let trimmed = line.trim().to_lowercase();
            
            if trimmed.is_empty() {
                formatted.push('\n');
                continue;
            }

            // Decrease indent for certain keywords
            if trimmed.starts_with("end ") || trimmed == "end" || trimmed.starts_with("else") ||
               trimmed.starts_with("elsif") || trimmed.starts_with("when") {
                indent_level = indent_level.saturating_sub(1);
            }

            // Add indentation
            for _ in 0..(indent_level * indent_size) {
                formatted.push(' ');
            }
            formatted.push_str(line.trim());
            formatted.push('\n');

            // Increase indent for certain keywords
            if trimmed.contains("architecture ") || trimmed.contains("entity ") ||
               trimmed.contains("process") || trimmed.contains("if ") ||
               trimmed.contains("case ") || trimmed.starts_with("when ") {
                indent_level += 1;
            }
        }

        formatted
    }

    pub fn add_line_numbers(code: &str) -> String {
        let mut numbered = String::new();
        for (i, line) in code.lines().enumerate() {
            numbered.push_str(&format!("{:4}: {}\n", i + 1, line));
        }
        numbered
    }

    pub fn convert_to_uppercase_keywords(code: &str) -> String {
        let keywords = vec![
            "entity", "architecture", "begin", "end", "port", "signal", "process",
            "if", "then", "else", "elsif", "case", "when", "others", "and", "or",
            "not", "xor", "nand", "nor", "library", "use", "std_logic", "rising_edge"
        ];

        let mut result = code.to_string();
        for keyword in keywords {
            let pattern = format!("\\b{}\\b", keyword);
            result = regex::Regex::new(&pattern)
                .unwrap()
                .replace_all(&result, keyword.to_uppercase())
                .to_string();
        }
        result
    }
}