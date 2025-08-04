use crate::generation::{GenerationError, GenerationResult};
use crate::evaluation::TruthTable;
use crate::parsing::BooleanExpr;
use rand::{Rng, SeedableRng};
use rand::rngs::StdRng;

/// Test pattern generation strategies
#[derive(Debug, Clone)]
pub enum TestStrategy {
    Exhaustive,           // Test all possible input combinations
    RandomSampling(usize), // Random sampling with specified count
    EdgeCases,            // Focus on boundary conditions
    Directed(Vec<TestVector>), // User-specified test vectors
    Coverage(CoverageMetric), // Coverage-driven testing
}

#[derive(Debug, Clone)]
pub enum CoverageMetric {
    StatementCoverage,
    BranchCoverage,
    ToggleCoverage,
    FSMCoverage,
}

/// Individual test vector
#[derive(Debug, Clone)]
pub struct TestVector {
    pub inputs: Vec<bool>,
    pub expected_output: bool,
    pub description: Option<String>,
    pub delay: Option<f64>,
}

impl TestVector {
    pub fn new(inputs: Vec<bool>, expected_output: bool) -> Self {
        Self {
            inputs,
            expected_output,
            description: None,
            delay: None,
        }
    }

    pub fn with_description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    pub fn with_delay(mut self, delay: f64) -> Self {
        self.delay = Some(delay);
        self
    }
}

/// Testbench configuration
#[derive(Debug, Clone)]
pub struct TestbenchConfig {
    pub module_name: String,
    pub clock_period: f64,
    pub reset_duration: f64,
    pub setup_time: f64,
    pub hold_time: f64,
    pub include_assertions: bool,
    pub include_coverage: bool,
    pub generate_waveform_dumps: bool,
    pub timeout_cycles: Option<usize>,
    pub random_seed: Option<u64>,
}

impl Default for TestbenchConfig {
    fn default() -> Self {
        Self {
            module_name: "testbench".to_string(),
            clock_period: 10.0, // 10ns = 100MHz
            reset_duration: 20.0,
            setup_time: 1.0,
            hold_time: 1.0,
            include_assertions: true,
            include_coverage: false,
            generate_waveform_dumps: true,
            timeout_cycles: Some(1000),
            random_seed: None,
        }
    }
}

/// Universal testbench generator supporting multiple HDL formats
#[derive(Debug)]
pub struct TestbenchGenerator {
    pub config: TestbenchConfig,
    pub test_strategy: TestStrategy,
    pub hdl_format: HdlFormat,
}

#[derive(Debug, Clone)]
pub enum HdlFormat {
    Verilog,
    SystemVerilog,
    VHDL,
}

impl TestbenchGenerator {
    pub fn new(config: TestbenchConfig, test_strategy: TestStrategy) -> Self {
        Self {
            config,
            test_strategy,
            hdl_format: HdlFormat::Verilog,
        }
    }

    pub fn with_format(mut self, format: HdlFormat) -> Self {
        self.hdl_format = format;
        self
    }

    /// Generate testbench from Boolean expression
    pub fn generate_from_expression(&self, expr: &BooleanExpr, dut_module_name: &str) -> GenerationResult<String> {
        let truth_table = TruthTable::from_expression(expr)
            .map_err(|e| GenerationError::testbench_generation_failed(
                "expression-based".to_string(),
                format!("Failed to generate truth table: {}", e),
                None,
                "Testbench generation from Boolean expression".to_string(),
            ))?;

        self.generate_from_truth_table(&truth_table, dut_module_name)
    }

    /// Generate testbench from truth table
    pub fn generate_from_truth_table(&self, truth_table: &TruthTable, dut_module_name: &str) -> GenerationResult<String> {
        let test_vectors = self.generate_test_vectors(truth_table)?;
        
        match self.hdl_format {
            HdlFormat::Verilog => self.generate_verilog_testbench(&test_vectors, truth_table, dut_module_name),
            HdlFormat::SystemVerilog => self.generate_systemverilog_testbench(&test_vectors, truth_table, dut_module_name),
            HdlFormat::VHDL => self.generate_vhdl_testbench(&test_vectors, truth_table, dut_module_name),
        }
    }

    fn generate_test_vectors(&self, truth_table: &TruthTable) -> GenerationResult<Vec<TestVector>> {
        match &self.test_strategy {
            TestStrategy::Exhaustive => {
                let mut vectors = Vec::new();
                for (i, row) in truth_table.rows.iter().enumerate() {
                    vectors.push(TestVector::new(row.inputs.clone(), row.output)
                        .with_description(format!("Exhaustive test case {}", i)));
                }
                Ok(vectors)
            }
            TestStrategy::RandomSampling(count) => {
                self.generate_random_vectors(truth_table, *count)
            }
            TestStrategy::EdgeCases => {
                self.generate_edge_case_vectors(truth_table)
            }
            TestStrategy::Directed(vectors) => {
                Ok(vectors.clone())
            }
            TestStrategy::Coverage(metric) => {
                self.generate_coverage_driven_vectors(truth_table, metric)
            }
        }
    }

    fn generate_random_vectors(&self, truth_table: &TruthTable, count: usize) -> GenerationResult<Vec<TestVector>> {
        let mut rng = match self.config.random_seed {
            Some(seed) => StdRng::seed_from_u64(seed),
            None => StdRng::from_os_rng(),
        };

        let mut vectors = Vec::new();
        let var_count = truth_table.variable_count();

        for i in 0..count {
            let mut inputs = Vec::new();
            for _ in 0..var_count {
                inputs.push(rng.gen_bool(0.5));
            }

            // Find expected output from truth table
            let expected_output = truth_table.rows.iter()
                .find(|row| row.inputs == inputs)
                .map(|row| row.output)
                .unwrap_or(false);

            vectors.push(TestVector::new(inputs, expected_output)
                .with_description(format!("Random test case {}", i)));
        }

        Ok(vectors)
    }

    fn generate_edge_case_vectors(&self, truth_table: &TruthTable) -> GenerationResult<Vec<TestVector>> {
        let mut vectors = Vec::new();
        let var_count = truth_table.variable_count();

        // All zeros
        let all_zeros = vec![false; var_count];
        if let Some(row) = truth_table.rows.iter().find(|row| row.inputs == all_zeros) {
            vectors.push(TestVector::new(all_zeros, row.output)
                .with_description("All inputs false".to_string()));
        }

        // All ones
        let all_ones = vec![true; var_count];
        if let Some(row) = truth_table.rows.iter().find(|row| row.inputs == all_ones) {
            vectors.push(TestVector::new(all_ones, row.output)
                .with_description("All inputs true".to_string()));
        }

        // Single bit variations
        for i in 0..var_count {
            let mut single_true = vec![false; var_count];
            single_true[i] = true;
            
            if let Some(row) = truth_table.rows.iter().find(|row| row.inputs == single_true) {
                vectors.push(TestVector::new(single_true, row.output)
                    .with_description(format!("Only input {} true", truth_table.variables[i])));
            }
        }

        Ok(vectors)
    }

    fn generate_coverage_driven_vectors(&self, truth_table: &TruthTable, _metric: &CoverageMetric) -> GenerationResult<Vec<TestVector>> {
        // Simplified coverage-driven generation
        // In practice, this would implement sophisticated coverage algorithms
        let mut vectors = Vec::new();

        // Ensure we cover all output transitions (0->1 and 1->0)
        let mut prev_output = None;
        for row in &truth_table.rows {
            if let Some(prev) = prev_output {
                if prev != row.output {
                    vectors.push(TestVector::new(row.inputs.clone(), row.output)
                        .with_description(format!("Output transition: {} -> {}", 
                            if prev { "1" } else { "0" },
                            if row.output { "1" } else { "0" })));
                }
            }
            prev_output = Some(row.output);
        }

        // If no transitions found, add some basic coverage
        if vectors.is_empty() {
            vectors.extend(self.generate_edge_case_vectors(truth_table)?);
        }

        Ok(vectors)
    }

    fn generate_verilog_testbench(&self, test_vectors: &[TestVector], truth_table: &TruthTable, dut_module_name: &str) -> GenerationResult<String> {
        let mut tb = String::new();

        // Header
        tb.push_str(&format!(
            "//==============================================================================\n\
             // Testbench for module {}\n\
             // Generated by Kiln Logic Synthesis Tool\n\
             // Test strategy: {:?}\n\
             // Test vectors: {}\n\
             //==============================================================================\n\n",
            dut_module_name, self.test_strategy, test_vectors.len()
        ));

        // Timescale
        tb.push_str("`timescale 1ns / 1ps\n\n");

        // Module declaration
        tb.push_str(&format!("module {}_tb();\n\n", self.config.module_name));

        // Signal declarations
        for var in &truth_table.variables {
            tb.push_str(&format!("    reg {};\n", sanitize_verilog_identifier(var)));
        }
        tb.push_str("    wire result;\n");
        tb.push_str("    reg clk;\n");
        tb.push_str("    reg rst;\n\n");

        // Test control signals
        tb.push_str("    integer test_count;\n");
        tb.push_str("    integer error_count;\n\n");

        // DUT instantiation
        tb.push_str(&format!("    {} dut (\n", dut_module_name));
        for var in &truth_table.variables {
            tb.push_str(&format!("        .{}({}),\n", 
                sanitize_verilog_identifier(var), 
                sanitize_verilog_identifier(var)));
        }
        tb.push_str("        .result(result)\n");
        tb.push_str("    );\n\n");

        // Clock generation
        tb.push_str(&format!("    // Clock generation - Period: {:.1}ns\n", self.config.clock_period));
        tb.push_str("    initial begin\n");
        tb.push_str("        clk = 0;\n");
        tb.push_str(&format!("        forever #({:.1}) clk = ~clk;\n", self.config.clock_period / 2.0));
        tb.push_str("    end\n\n");

        // Waveform dump
        if self.config.generate_waveform_dumps {
            tb.push_str("    // Waveform dumping\n");
            tb.push_str("    initial begin\n");
            tb.push_str(&format!("        $dumpfile(\"{}_tb.vcd\");\n", self.config.module_name));
            tb.push_str("        $dumpvars(0, dut);\n");
            tb.push_str("    end\n\n");
        }

        // Main test sequence
        tb.push_str("    // Main test sequence\n");
        tb.push_str("    initial begin\n");
        tb.push_str("        test_count = 0;\n");
        tb.push_str("        error_count = 0;\n\n");

        // Reset sequence
        tb.push_str("        // Reset sequence\n");
        tb.push_str("        rst = 1;\n");
        for var in &truth_table.variables {
            tb.push_str(&format!("        {} = 0;\n", sanitize_verilog_identifier(var)));
        }
        tb.push_str(&format!("        #{:.1};\n", self.config.reset_duration));
        tb.push_str("        rst = 0;\n");
        tb.push_str(&format!("        #{:.1};\n\n", self.config.clock_period));

        // Test vectors
        for (i, vector) in test_vectors.iter().enumerate() {
            if let Some(ref desc) = vector.description {
                tb.push_str(&format!("        // Test {}: {}\n", i, desc));
            } else {
                tb.push_str(&format!("        // Test {}\n", i));
            }

            tb.push_str("        test_count = test_count + 1;\n");

            // Apply inputs
            for (j, &input_val) in vector.inputs.iter().enumerate() {
                tb.push_str(&format!("        {} = 1'b{};\n", 
                    sanitize_verilog_identifier(&truth_table.variables[j]),
                    if input_val { "1" } else { "0" }));
            }

            // Wait for setup time
            tb.push_str(&format!("        #{:.1};\n", self.config.setup_time));

            // Check result
            if self.config.include_assertions {
                tb.push_str(&format!("        if (result !== 1'b{}) begin\n", 
                    if vector.expected_output { "1" } else { "0" }));
                tb.push_str("            error_count = error_count + 1;\n");
                
                let input_str: String = vector.inputs.iter()
                    .map(|&b| if b { "1" } else { "0" })
                    .collect();
                
                tb.push_str(&format!(
                    "            $display(\"ERROR Test {}: Input {}, Expected {}, Got %b\", result);\n",
                    i, input_str, if vector.expected_output { "1" } else { "0" }
                ));
                tb.push_str("        end else begin\n");
                tb.push_str(&format!("            $display(\"PASS Test {}: Input {}\");\n", i, input_str));
                tb.push_str("        end\n");
            }

            // Additional delay if specified
            if let Some(delay) = vector.delay {
                tb.push_str(&format!("        #{:.1};\n", delay));
            } else {
                tb.push_str(&format!("        #{:.1};\n", self.config.hold_time));
            }

            tb.push_str("\n");
        }

        // Test summary
        tb.push_str("        // Test summary\n");
        tb.push_str("        $display(\"\\n=== Test Summary ===\");\n");
        tb.push_str("        $display(\"Total tests: %d\", test_count);\n");
        tb.push_str("        $display(\"Errors: %d\", error_count);\n");
        tb.push_str("        if (error_count == 0) begin\n");
        tb.push_str("            $display(\"All tests PASSED!\");\n");
        tb.push_str("        end else begin\n");
        tb.push_str("            $display(\"%d tests FAILED!\", error_count);\n");
        tb.push_str("        end\n\n");

        // Timeout check
        if let Some(timeout) = self.config.timeout_cycles {
            tb.push_str(&format!("        #{:.1};\n", timeout as f64 * self.config.clock_period));
            tb.push_str("        $display(\"Testbench timeout reached\");\n");
        }

        tb.push_str("        $finish;\n");
        tb.push_str("    end\n\n");

        // Timeout watchdog
        if let Some(timeout) = self.config.timeout_cycles {
            tb.push_str("    // Timeout watchdog\n");
            tb.push_str("    initial begin\n");
            tb.push_str(&format!("        #{:.1};\n", (timeout + 100) as f64 * self.config.clock_period));
            tb.push_str("        $display(\"ERROR: Testbench timeout!\");\n");
            tb.push_str("        $finish;\n");
            tb.push_str("    end\n\n");
        }

        tb.push_str("endmodule\n");

        Ok(tb)
    }

    fn generate_systemverilog_testbench(&self, test_vectors: &[TestVector], truth_table: &TruthTable, dut_module_name: &str) -> GenerationResult<String> {
        let mut tb = String::new();

        // Header
        tb.push_str(&format!(
            "//==============================================================================\n\
             // SystemVerilog Testbench for module {}\n\
             // Generated by Kiln Logic Synthesis Tool\n\
             // Test strategy: {:?}\n\
             //==============================================================================\n\n",
            dut_module_name, self.test_strategy
        ));

        // Program block for testbench
        tb.push_str(&format!("program {}_tb;\n\n", self.config.module_name));

        // Interface or signals
        for var in &truth_table.variables {
            tb.push_str(&format!("    logic {};\n", sanitize_verilog_identifier(var)));
        }
        tb.push_str("    logic result;\n");
        tb.push_str("    logic clk = 0;\n\n");

        // DUT instantiation
        tb.push_str(&format!("    {} dut (\n", dut_module_name));
        for var in &truth_table.variables {
            tb.push_str(&format!("        .{}({}),\n", 
                sanitize_verilog_identifier(var), 
                sanitize_verilog_identifier(var)));
        }
        tb.push_str("        .result(result)\n");
        tb.push_str("    );\n\n");

        // Clock generation
        tb.push_str("    // Clock generation\n");
        tb.push_str(&format!("    always #({:.1}ns) clk = ~clk;\n\n", self.config.clock_period / 2.0));

        // Test class for organized testing
        tb.push_str("    class TestVector;\n");
        tb.push_str(&format!("        bit [{}:0] inputs;\n", truth_table.variable_count() - 1));
        tb.push_str("        bit expected_output;\n");
        tb.push_str("        string description;\n\n");
        tb.push_str("        function new(bit inputs[], bit expected, string desc = \"\");\n");
        tb.push_str("            this.inputs = inputs;\n");
        tb.push_str("            this.expected_output = expected;\n");
        tb.push_str("            this.description = desc;\n");
        tb.push_str("        endfunction\n");
        tb.push_str("    endclass\n\n");

        // Main test program
        tb.push_str("    initial begin\n");
        tb.push_str("        TestVector test_queue[$];\n");
        tb.push_str("        int test_count = 0;\n");
        tb.push_str("        int error_count = 0;\n\n");

        // Populate test queue
        tb.push_str("        // Populate test vectors\n");
        for (i, vector) in test_vectors.iter().enumerate() {
            let inputs_str = vector.inputs.iter()
                .map(|&b| if b { "1" } else { "0" })
                .collect::<Vec<_>>()
                .join("");
            
            let default_desc = format!("Test {}", i);
            let desc = vector.description.as_ref()
                .map(|s| s.as_str())
                .unwrap_or(&default_desc);

            tb.push_str(&format!("        test_queue.push_back(new('{}, 1'b{}, \"{}\"));\n",
                inputs_str,
                if vector.expected_output { "1" } else { "0" },
                desc));
        }

        tb.push_str("\n        // Execute tests\n");
        tb.push_str("        foreach (test_queue[i]) begin\n");
        tb.push_str("            TestVector tv = test_queue[i];\n");
        tb.push_str("            test_count++;\n\n");

        // Apply test vector
        tb.push_str("            // Apply inputs\n");
        for (j, var) in truth_table.variables.iter().enumerate() {
            tb.push_str(&format!("            {} = tv.inputs[{}];\n", 
                sanitize_verilog_identifier(var), j));
        }

        tb.push_str(&format!("            #({:.1}ns);\n\n", self.config.setup_time));

        // Check result with assertions
        if self.config.include_assertions {
            tb.push_str("            // Check result\n");
            tb.push_str("            assert (result === tv.expected_output) begin\n");
            tb.push_str("                $display(\"PASS: %s - Input: %b, Output: %b\", tv.description, tv.inputs, result);\n");
            tb.push_str("            end else begin\n");
            tb.push_str("                error_count++;\n");
            tb.push_str("                $error(\"FAIL: %s - Input: %b, Expected: %b, Got: %b\", \n");
            tb.push_str("                       tv.description, tv.inputs, tv.expected_output, result);\n");
            tb.push_str("            end\n");
        }

        tb.push_str(&format!("            #({:.1}ns);\n", self.config.hold_time));
        tb.push_str("        end\n\n");

        // Final report
        tb.push_str("        // Final report\n");
        tb.push_str("        $display(\"\\n=== Final Report ===\");\n");
        tb.push_str("        $display(\"Tests run: %0d\", test_count);\n");
        tb.push_str("        $display(\"Errors: %0d\", error_count);\n");
        tb.push_str("        if (error_count == 0)\n");
        tb.push_str("            $display(\"*** ALL TESTS PASSED ***\");\n");
        tb.push_str("        else\n");
        tb.push_str("            $display(\"*** %0d TESTS FAILED ***\", error_count);\n\n");

        tb.push_str("        $finish;\n");
        tb.push_str("    end\n\n");

        tb.push_str("endprogram\n");

        Ok(tb)
    }

    fn generate_vhdl_testbench(&self, test_vectors: &[TestVector], truth_table: &TruthTable, dut_module_name: &str) -> GenerationResult<String> {
        let mut tb = String::new();

        // Header
        tb.push_str(&format!(
            "--------------------------------------------------------------------------------\n\
             -- VHDL Testbench for entity {}\n\
             -- Generated by Kiln Logic Synthesis Tool\n\
             -- Test strategy: {:?}\n\
             --------------------------------------------------------------------------------\n\n",
            dut_module_name, self.test_strategy
        ));

        // Library declarations
        tb.push_str("library IEEE;\n");
        tb.push_str("use IEEE.STD_LOGIC_1164.ALL;\n");
        tb.push_str("use IEEE.NUMERIC_STD.ALL;\n");
        tb.push_str("use STD.TEXTIO.ALL;\n");
        tb.push_str("use IEEE.STD_LOGIC_TEXTIO.ALL;\n\n");

        // Entity declaration
        tb.push_str(&format!("entity {}_tb is\n", self.config.module_name));
        tb.push_str(&format!("end entity {}_tb;\n\n", self.config.module_name));

        // Architecture
        tb.push_str(&format!("architecture behavioral of {}_tb is\n\n", self.config.module_name));

        // Component declaration
        tb.push_str(&format!("    component {}\n", dut_module_name));
        tb.push_str("        port (\n");
        for var in &truth_table.variables {
            tb.push_str(&format!("            {} : in  STD_LOGIC;\n", sanitize_vhdl_identifier(var)));
        }
        tb.push_str("            result : out STD_LOGIC\n");
        tb.push_str("        );\n");
        tb.push_str("    end component;\n\n");

        // Signal declarations
        for var in &truth_table.variables {
            tb.push_str(&format!("    signal {} : STD_LOGIC := '0';\n", sanitize_vhdl_identifier(var)));
        }
        tb.push_str("    signal result : STD_LOGIC;\n");
        tb.push_str("    signal clk : STD_LOGIC := '0';\n");
        tb.push_str("    signal test_complete : BOOLEAN := FALSE;\n\n");

        // Constants
        tb.push_str(&format!("    constant CLK_PERIOD : time := {:.1} ns;\n\n", self.config.clock_period));

        tb.push_str("begin\n\n");

        // DUT instantiation
        tb.push_str(&format!("    dut: {}\n", dut_module_name));
        tb.push_str("        port map (\n");
        for var in &truth_table.variables {
            let sanitized = sanitize_vhdl_identifier(var);
            tb.push_str(&format!("            {} => {},\n", sanitized, sanitized));
        }
        tb.push_str("            result => result\n");
        tb.push_str("        );\n\n");

        // Clock process
        tb.push_str("    clk_process: process\n");
        tb.push_str("    begin\n");
        tb.push_str("        while not test_complete loop\n");
        tb.push_str("            clk <= '0';\n");
        tb.push_str("            wait for CLK_PERIOD / 2;\n");
        tb.push_str("            clk <= '1';\n");
        tb.push_str("            wait for CLK_PERIOD / 2;\n");
        tb.push_str("        end loop;\n");
        tb.push_str("        wait;\n");
        tb.push_str("    end process clk_process;\n\n");

        // Test process
        tb.push_str("    test_process: process\n");
        tb.push_str("        variable test_count : integer := 0;\n");
        tb.push_str("        variable error_count : integer := 0;\n");
        tb.push_str("        variable l : line;\n");
        tb.push_str("    begin\n");
        tb.push_str("        -- Wait for initial settling\n");
        tb.push_str("        wait for CLK_PERIOD;\n\n");

        // Test vectors
        for (i, vector) in test_vectors.iter().enumerate() {
            if let Some(ref desc) = vector.description {
                tb.push_str(&format!("        -- Test {}: {}\n", i, desc));
            } else {
                tb.push_str(&format!("        -- Test {}\n", i));
            }

            tb.push_str("        test_count := test_count + 1;\n");

            // Apply inputs
            for (j, &input_val) in vector.inputs.iter().enumerate() {
                tb.push_str(&format!("        {} <= '{}';\n", 
                    sanitize_vhdl_identifier(&truth_table.variables[j]),
                    if input_val { "1" } else { "0" }));
            }

            tb.push_str("        wait for CLK_PERIOD;\n");

            // Check result
            let expected = if vector.expected_output { "1" } else { "0" };
            tb.push_str(&format!("        assert result = '{}'\n", expected));
            
            let input_str: String = vector.inputs.iter()
                .map(|&b| if b { "1" } else { "0" })
                .collect();

            tb.push_str(&format!("            report \"Test {} failed: input {}, expected {}, got \" & std_logic'image(result)\n", 
                i, input_str, expected));
            tb.push_str("            severity error;\n\n");
        }

        tb.push_str("        -- Test summary\n");
        tb.push_str("        write(l, string'(\"Test completed successfully\"));\n");
        tb.push_str("        writeline(output, l);\n");
        tb.push_str("        test_complete <= TRUE;\n");
        tb.push_str("        wait;\n");
        tb.push_str("    end process test_process;\n\n");

        tb.push_str("end architecture behavioral;\n");

        Ok(tb)
    }
}

fn sanitize_verilog_identifier(name: &str) -> String {
    let mut sanitized = String::new();
    let mut first_char = true;

    for ch in name.chars() {
        if first_char {
            if ch.is_alphabetic() || ch == '_' {
                sanitized.push(ch);
            } else if ch.is_ascii_digit() {
                sanitized.push('_');
                sanitized.push(ch);
            } else {
                sanitized.push('_');
            }
            first_char = false;
        } else if ch.is_alphanumeric() || ch == '_' {
            sanitized.push(ch);
        } else {
            sanitized.push('_');
        }
    }

    if sanitized.is_empty() {
        "signal".to_string()
    } else {
        sanitized
    }
}

fn sanitize_vhdl_identifier(name: &str) -> String {
    let mut sanitized = name.to_lowercase();
    sanitized = sanitized.chars()
        .map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    
    if sanitized.chars().next().map_or(false, |c| c.is_ascii_digit()) {
sanitized = format!("sig_{}", sanitized);
   }

   if sanitized.is_empty() {
       "signal".to_string()
   } else {
       sanitized
   }
}

/// Coverage analysis for testbenches
pub mod coverage {
   use super::*;

   #[derive(Debug, Clone)]
   pub struct CoverageReport {
       pub statement_coverage: f64,
       pub branch_coverage: f64,
       pub toggle_coverage: f64,
       pub functional_coverage: f64,
       pub total_tests: usize,
       pub passed_tests: usize,
       pub failed_tests: usize,
   }

   impl CoverageReport {
       pub fn new() -> Self {
           Self {
               statement_coverage: 0.0,
               branch_coverage: 0.0,
               toggle_coverage: 0.0,
               functional_coverage: 0.0,
               total_tests: 0,
               passed_tests: 0,
               failed_tests: 0,
           }
       }

       pub fn overall_coverage(&self) -> f64 {
           (self.statement_coverage + self.branch_coverage + 
            self.toggle_coverage + self.functional_coverage) / 4.0
       }

       pub fn is_adequate(&self, threshold: f64) -> bool {
           self.overall_coverage() >= threshold
       }
   }

   pub fn analyze_test_coverage(test_vectors: &[TestVector], truth_table: &TruthTable) -> CoverageReport {
       let mut report = CoverageReport::new();
       report.total_tests = test_vectors.len();

       // Statement coverage - all truth table rows covered
       let covered_rows: std::collections::HashSet<_> = test_vectors.iter()
           .map(|tv| &tv.inputs)
           .collect();
       
       let total_rows = truth_table.rows.len();
       report.statement_coverage = if total_rows > 0 {
           (covered_rows.len() as f64 / total_rows as f64) * 100.0
       } else {
           100.0
       };

       // Branch coverage - both true and false outputs exercised
       let has_true_output = test_vectors.iter().any(|tv| tv.expected_output);
       let has_false_output = test_vectors.iter().any(|tv| !tv.expected_output);
       report.branch_coverage = match (has_true_output, has_false_output) {
           (true, true) => 100.0,
           (true, false) | (false, true) => 50.0,
           (false, false) => 0.0,
       };

       // Toggle coverage - all input bits toggled
       let var_count = truth_table.variable_count();
       let mut toggle_count = 0;
       
       for i in 0..var_count {
           let has_zero = test_vectors.iter().any(|tv| !tv.inputs[i]);
           let has_one = test_vectors.iter().any(|tv| tv.inputs[i]);
           if has_zero && has_one {
               toggle_count += 1;
           }
       }
       
       report.toggle_coverage = if var_count > 0 {
           (toggle_count as f64 / var_count as f64) * 100.0
       } else {
           100.0
       };

       // Functional coverage - simplified metric
       report.functional_coverage = (report.statement_coverage + report.branch_coverage) / 2.0;

       // Assume all tests pass for now (would need actual simulation results)
       report.passed_tests = report.total_tests;
       report.failed_tests = 0;

       report
   }
}

/// Utilities for test vector manipulation
pub mod utils {
   use super::*;

   /// Convert truth table to test vectors
   pub fn truth_table_to_vectors(truth_table: &TruthTable) -> Vec<TestVector> {
       truth_table.rows.iter()
           .enumerate()
           .map(|(i, row)| {
               TestVector::new(row.inputs.clone(), row.output)
                   .with_description(format!("Truth table row {}", i))
           })
           .collect()
   }

   /// Merge multiple test vector sets
   pub fn merge_test_vectors(vector_sets: Vec<Vec<TestVector>>) -> Vec<TestVector> {
       let mut merged = Vec::new();
       let mut seen = std::collections::HashSet::new();

       for set in vector_sets {
           for vector in set {
               // Use inputs as uniqueness key
               let key = vector.inputs.clone();
               if !seen.contains(&key) {
                   seen.insert(key);
                   merged.push(vector);
               }
           }
       }

       merged
   }

   /// Filter test vectors by criteria
   pub fn filter_vectors<F>(vectors: Vec<TestVector>, predicate: F) -> Vec<TestVector>
   where
       F: Fn(&TestVector) -> bool,
   {
       vectors.into_iter().filter(predicate).collect()
   }

   /// Sort test vectors by complexity or other criteria
   pub fn sort_vectors_by_complexity(mut vectors: Vec<TestVector>) -> Vec<TestVector> {
       vectors.sort_by_key(|v| v.inputs.iter().filter(|&&b| b).count());
       vectors
   }

   /// Generate constrained random vectors
   pub fn generate_constrained_random(
       variable_count: usize,
       constraints: Vec<Box<dyn Fn(&[bool]) -> bool>>,
       max_attempts: usize,
   ) -> Vec<TestVector> {
       use rand::Rng;
       
       let mut rng = rand::thread_rng();
       let mut vectors = Vec::new();
       let mut attempts = 0;

       while attempts < max_attempts {
           let mut inputs = Vec::new();
           for _ in 0..variable_count {
               inputs.push(rng.gen_bool(0.5));
           }

           // Check all constraints
           if constraints.iter().all(|constraint| constraint(&inputs)) {
               // For this implementation, we can't easily determine expected output
               // without the original truth table, so we'll use false as placeholder
               vectors.push(TestVector::new(inputs, false)
                   .with_description("Constrained random".to_string()));
           }

           attempts += 1;
       }

       vectors
   }
}

