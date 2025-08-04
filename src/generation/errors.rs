use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct GenerationError {
    pub kind: GenerationErrorKind,
    pub context: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum GenerationErrorKind {
    UnsupportedGateType {
        gate_type: String,
        target_library: String,
        available_gates: Vec<String>,
    },
    TimingConstraintViolation {
        critical_path_delay: f64,
        max_allowed_delay: f64,
        violating_path: Vec<String>,
    },
    InvalidModuleName {
        proposed_name: String,
        reason: String,
        suggested_name: Option<String>,
    },
    TechnologyMappingFailed {
        expression_complexity: String,
        target_technology: String,
        reason: String,
        fallback_options: Vec<String>,
    },
    ResourceExhaustion {
        resource_type: String,
        required_amount: usize,
        available_amount: usize,
        optimization_suggestions: Vec<String>,
    },
    SynthesisTargetMismatch {
        source_format: String,
        target_format: String,
        conversion_path: Vec<String>,
    },
    TestbenchGenerationFailed {
        test_type: String,
        reason: String,
        partial_testbench: Option<String>,
    },
    HDLSyntaxError {
        hdl_type: String,
        line_number: Option<usize>,
        syntax_issue: String,
        suggested_fix: String,
    },
    PortMappingConflict {
        port_name: String,
        conflicting_signals: Vec<String>,
        resolution_strategy: String,
    },
    UnsupportedExpressionStructure {
        expression_type: String,
        problematic_construct: String,
        supported_alternatives: Vec<String>,
    },
}

impl GenerationError {
    pub fn new(kind: GenerationErrorKind, context: String) -> Self {
        Self { kind, context }
    }

    pub fn unsupported_gate_type(
        gate_type: String,
        target_library: String,
        available_gates: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::UnsupportedGateType {
                gate_type,
                target_library,
                available_gates,
            },
            context,
        )
    }

    pub fn timing_constraint_violation(
        critical_path_delay: f64,
        max_allowed_delay: f64,
        violating_path: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::TimingConstraintViolation {
                critical_path_delay,
                max_allowed_delay,
                violating_path,
            },
            context,
        )
    }

    pub fn invalid_module_name(
        proposed_name: String,
        reason: String,
        suggested_name: Option<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::InvalidModuleName {
                proposed_name,
                reason,
                suggested_name,
            },
            context,
        )
    }

    pub fn technology_mapping_failed(
        expression_complexity: String,
        target_technology: String,
        reason: String,
        fallback_options: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::TechnologyMappingFailed {
                expression_complexity,
                target_technology,
                reason,
                fallback_options,
            },
            context,
        )
    }

    pub fn resource_exhaustion(
        resource_type: String,
        required_amount: usize,
        available_amount: usize,
        optimization_suggestions: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::ResourceExhaustion {
                resource_type,
                required_amount,
                available_amount,
                optimization_suggestions,
            },
            context,
        )
    }

    pub fn synthesis_target_mismatch(
        source_format: String,
        target_format: String,
        conversion_path: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::SynthesisTargetMismatch {
                source_format,
                target_format,
                conversion_path,
            },
            context,
        )
    }

    pub fn testbench_generation_failed(
        test_type: String,
        reason: String,
        partial_testbench: Option<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::TestbenchGenerationFailed {
                test_type,
                reason,
                partial_testbench,
            },
            context,
        )
    }

    pub fn hdl_syntax_error(
        hdl_type: String,
        line_number: Option<usize>,
        syntax_issue: String,
        suggested_fix: String,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::HDLSyntaxError {
                hdl_type,
                line_number,
                syntax_issue,
                suggested_fix,
            },
            context,
        )
    }

    pub fn port_mapping_conflict(
        port_name: String,
        conflicting_signals: Vec<String>,
        resolution_strategy: String,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::PortMappingConflict {
                port_name,
                conflicting_signals,
                resolution_strategy,
            },
            context,
        )
    }

    pub fn unsupported_expression_structure(
        expression_type: String,
        problematic_construct: String,
        supported_alternatives: Vec<String>,
        context: String,
    ) -> Self {
        Self::new(
            GenerationErrorKind::UnsupportedExpressionStructure {
                expression_type,
                problematic_construct,
                supported_alternatives,
            },
            context,
        )
    }
}

impl fmt::Display for GenerationErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GenerationErrorKind::UnsupportedGateType { gate_type, target_library, available_gates } => {
                write!(f, "Gate type '{}' not supported in {} library. Available gates: [{}]", 
                       gate_type, target_library, available_gates.join(", "))
            }
            GenerationErrorKind::TimingConstraintViolation { critical_path_delay, max_allowed_delay, violating_path } => {
                write!(f, "Timing violation: critical path {:.2}ns exceeds limit of {:.2}ns. Path: {}", 
                       critical_path_delay, max_allowed_delay, violating_path.join(" -> "))
            }
            GenerationErrorKind::InvalidModuleName { proposed_name, reason, suggested_name } => {
                match suggested_name {
                    Some(suggestion) => write!(f, "Invalid module name '{}': {}. Suggested: '{}'", 
                                              proposed_name, reason, suggestion),
                    None => write!(f, "Invalid module name '{}': {}", proposed_name, reason),
                }
            }
            GenerationErrorKind::TechnologyMappingFailed { expression_complexity, target_technology, reason, fallback_options } => {
                write!(f, "Failed to map {} expression to {}: {}. Fallbacks: [{}]", 
                       expression_complexity, target_technology, reason, fallback_options.join(", "))
            }
            GenerationErrorKind::ResourceExhaustion { resource_type, required_amount, available_amount, .. } => {
                write!(f, "Insufficient {}: need {} but only {} available", 
                       resource_type, required_amount, available_amount)
            }
            GenerationErrorKind::SynthesisTargetMismatch { source_format, target_format, conversion_path } => {
                write!(f, "Cannot convert from {} to {}. Required conversion: {}", 
                       source_format, target_format, conversion_path.join(" -> "))
            }
            GenerationErrorKind::TestbenchGenerationFailed { test_type, reason, .. } => {
                write!(f, "Failed to generate {} testbench: {}", test_type, reason)
            }
            GenerationErrorKind::HDLSyntaxError { hdl_type, line_number, syntax_issue, suggested_fix } => {
                match line_number {
                    Some(line) => write!(f, "{} syntax error at line {}: {}. Fix: {}", 
                                        hdl_type, line, syntax_issue, suggested_fix),
                    None => write!(f, "{} syntax error: {}. Fix: {}", 
                                  hdl_type, syntax_issue, suggested_fix),
                }
            }
            GenerationErrorKind::PortMappingConflict { port_name, conflicting_signals, resolution_strategy } => {
                write!(f, "Port '{}' conflict with signals [{}]. Resolution: {}", 
                       port_name, conflicting_signals.join(", "), resolution_strategy)
            }
            GenerationErrorKind::UnsupportedExpressionStructure { expression_type, problematic_construct, supported_alternatives } => {
                write!(f, "{} contains unsupported construct '{}'. Use instead: [{}]", 
                       expression_type, problematic_construct, supported_alternatives.join(", "))
            }
        }
    }
}

impl fmt::Display for GenerationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Hardware generation error: {}", self.kind)?;
        if !self.context.is_empty() {
            writeln!(f, "Context: {}", self.context)?;
        }

        // Provide helpful suggestions based on error type
        match &self.kind {
            GenerationErrorKind::UnsupportedGateType { available_gates, .. } => {
                writeln!(f, "Help: Choose from available gates or switch to a different technology library")?;
                if !available_gates.is_empty() {
                    writeln!(f, "      Recommended: Use {} for basic logic", available_gates[0])?;
                }
            }
            GenerationErrorKind::TimingConstraintViolation { violating_path, .. } => {
                writeln!(f, "Help: Optimize the critical path or relax timing constraints")?;
                writeln!(f, "      Consider: Pipeline stages, parallel processing, or different gate sizing")?;
                if violating_path.len() > 3 {
                    writeln!(f, "      Path has {} stages - consider breaking into smaller blocks", violating_path.len())?;
                }
            }
            GenerationErrorKind::InvalidModuleName { suggested_name, .. } => {
                if let Some(suggestion) = suggested_name {
                    writeln!(f, "Help: Use the suggested name '{}' or choose a different valid identifier", suggestion)?;
                }
                writeln!(f, "      Module names must start with letter, contain only alphanumeric/underscore")?;
            }
            GenerationErrorKind::TechnologyMappingFailed { fallback_options, .. } => {
                writeln!(f, "Help: Simplify the expression or use a more capable technology library")?;
                if !fallback_options.is_empty() {
                    writeln!(f, "      Try fallback options: {}", fallback_options.join(", "))?;
                }
            }
            GenerationErrorKind::ResourceExhaustion { optimization_suggestions, .. } => {
                writeln!(f, "Help: Optimize resource usage or increase available resources")?;
                for suggestion in optimization_suggestions {
                    writeln!(f, "      - {}", suggestion)?;
                }
            }
            GenerationErrorKind::SynthesisTargetMismatch { conversion_path, .. } => {
                writeln!(f, "Help: Use intermediate conversion steps")?;
                writeln!(f, "      Conversion path: {}", conversion_path.join(" -> "))?;
            }
            GenerationErrorKind::TestbenchGenerationFailed { partial_testbench, .. } => {
                writeln!(f, "Help: Check input constraints and testbench requirements")?;
                if let Some(partial) = partial_testbench {
                    writeln!(f, "      Partial testbench generated - may be usable with manual fixes")?;
                    writeln!(f, "      Length: {} characters", partial.len())?;
                }
            }
            GenerationErrorKind::HDLSyntaxError { suggested_fix, .. } => {
                writeln!(f, "Help: {}", suggested_fix)?;
                writeln!(f, "      Verify HDL language version and synthesis tool compatibility")?;
            }
            GenerationErrorKind::PortMappingConflict { resolution_strategy, .. } => {
                writeln!(f, "Help: {}", resolution_strategy)?;
                writeln!(f, "      Consider renaming signals or using explicit port mapping")?;
            }
            GenerationErrorKind::UnsupportedExpressionStructure { supported_alternatives, .. } => {
                writeln!(f, "Help: Restructure expression using supported constructs")?;
                for alternative in supported_alternatives {
                    writeln!(f, "      - {}", alternative)?;
                }
            }
        }

        Ok(())
    }
}

impl std::error::Error for GenerationError {}

pub type GenerationResult<T> = Result<T, GenerationError>;

/// Helper functions for common error scenarios
pub mod helpers {
    use super::*;

    /// Create a gate library mismatch error
    pub fn gate_library_error(
        requested_gate: &str,
        library_name: &str,
        available: &[&str],
    ) -> GenerationError {
        GenerationError::unsupported_gate_type(
            requested_gate.to_string(),
            library_name.to_string(),
            available.iter().map(|s| s.to_string()).collect(),
            format!("Attempting to use '{}' gate in {} library", requested_gate, library_name),
        )
    }

    /// Create a module naming error with automatic suggestion
    pub fn module_naming_error(proposed_name: &str, issue: &str) -> GenerationError {
        let suggested_name = sanitize_module_name(proposed_name);
        GenerationError::invalid_module_name(
            proposed_name.to_string(),
            issue.to_string(),
            if suggested_name != proposed_name { 
                Some(suggested_name) 
            } else { 
                None 
            },
            "Module name validation".to_string(),
        )
    }

    /// Create a timing violation error
    pub fn timing_violation_error(
        actual_delay: f64,
        constraint: f64,
        path: &[&str],
    ) -> GenerationError {
        GenerationError::timing_constraint_violation(
            actual_delay,
            constraint,
            path.iter().map(|s| s.to_string()).collect(),
            format!("Critical path analysis: {:.1}% over timing budget", 
                   ((actual_delay - constraint) / constraint) * 100.0),
        )
    }

    /// Create a resource exhaustion error with optimization hints
    pub fn resource_limit_error(
        resource: &str,
        needed: usize,
        available: usize,
    ) -> GenerationError {
        let suggestions = generate_optimization_suggestions(resource, needed, available);
        GenerationError::resource_exhaustion(
            resource.to_string(),
            needed,
            available,
            suggestions,
            format!("Resource allocation: {}% over capacity", 
                   ((needed - available) * 100) / available),
        )
    }

    pub fn sanitize_module_name(name: &str) -> String {
        if name.is_empty() {
            return "generated_module".to_string();
        }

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

        // Special case: if result is just underscores or empty, use fallback
        if sanitized.is_empty() || sanitized.chars().all(|c| c == '_') {
            "generated_module".to_string()
        } else {
            sanitized
        }
    }

    fn generate_optimization_suggestions(
        resource: &str,
        needed: usize,
        available: usize,
    ) -> Vec<String> {
        let mut suggestions = Vec::new();
        let shortage_ratio = needed as f64 / available as f64;

        match resource {
            "LUTs" | "logic_cells" => {
                suggestions.push("Use resource sharing for similar operations".to_string());
                suggestions.push("Consider pipelining to reduce parallel resource usage".to_string());
                if shortage_ratio > 1.5 {
                    suggestions.push("Break design into multiple smaller modules".to_string());
                }
            }
            "memory" | "BRAM" => {
                suggestions.push("Use distributed RAM instead of block RAM".to_string());
                suggestions.push("Implement memory compression or smaller data types".to_string());
            }
            "DSP_blocks" => {
                suggestions.push("Use fabric logic for simple arithmetic operations".to_string());
                suggestions.push("Share multipliers across different clock cycles".to_string());
            }
            _ => {
                suggestions.push(format!("Reduce {} usage through design optimization", resource));
                suggestions.push("Consider alternative implementation strategies".to_string());
            }
        }

        suggestions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unsupported_gate_error() {
        let error = GenerationError::unsupported_gate_type(
            "XOR3".to_string(),
            "BasicGates".to_string(),
            vec!["AND".to_string(), "OR".to_string(), "NOT".to_string()],
            "Gate mapping phase".to_string(),
        );

        let error_msg = format!("{}", error);
        assert!(error_msg.contains("XOR3"));
        assert!(error_msg.contains("BasicGates"));
        assert!(error_msg.contains("AND, OR, NOT"));
        assert!(error_msg.contains("Choose from available gates"));
    }

    #[test]
    fn test_timing_constraint_violation() {
        let error = GenerationError::timing_constraint_violation(
            15.5,
            10.0,
            vec!["input".to_string(), "gate1".to_string(), "gate2".to_string(), "output".to_string()],
            "Critical path analysis".to_string(),
        );

        let error_msg = format!("{}", error);
        assert!(error_msg.contains("15.50"));
        assert!(error_msg.contains("10.00"));
        assert!(error_msg.contains("input -> gate1 -> gate2 -> output"));
        assert!(error_msg.contains("Pipeline stages"));
    }

    #[test]
    fn test_invalid_module_name_with_suggestion() {
        let error = GenerationError::invalid_module_name(
            "123_invalid".to_string(),
            "cannot start with digit".to_string(),
            Some("_123_invalid".to_string()),
            "Module validation".to_string(),
        );

        let error_msg = format!("{}", error);
        assert!(error_msg.contains("123_invalid"));
        assert!(error_msg.contains("cannot start with digit"));
        assert!(error_msg.contains("_123_invalid"));
    }

    #[test]
    fn test_resource_exhaustion_with_suggestions() {
        let error = GenerationError::resource_exhaustion(
            "LUTs".to_string(),
            150,
            100,
            vec!["Use resource sharing".to_string(), "Consider pipelining".to_string()],
            "FPGA synthesis".to_string(),
        );

        let error_msg = format!("{}", error);
        assert!(error_msg.contains("need 150 but only 100 available"));
        assert!(error_msg.contains("Use resource sharing"));
        assert!(error_msg.contains("Consider pipelining"));
    }

    #[test]
    fn test_hdl_syntax_error() {
        let error = GenerationError::hdl_syntax_error(
            "Verilog".to_string(),
            Some(42),
            "missing semicolon".to_string(),
            "add ';' at end of statement".to_string(),
            "Verilog generation".to_string(),
        );

        let error_msg = format!("{}", error);
        assert!(error_msg.contains("Verilog syntax error at line 42"));
        assert!(error_msg.contains("missing semicolon"));
        assert!(error_msg.contains("add ';' at end"));
    }

    #[test]
    fn test_helper_functions() {
        let gate_error = helpers::gate_library_error("NAND", "Simple", &["AND", "OR", "NOT"]);
        assert!(format!("{}", gate_error).contains("NAND"));

        let name_error = helpers::module_naming_error("123test", "starts with digit");
        assert!(format!("{}", name_error).contains("123test"));

        let timing_error = helpers::timing_violation_error(12.0, 10.0, &["a", "b", "c"]);
        assert!(format!("{}", timing_error).contains("20.0%"));

        let resource_error = helpers::resource_limit_error("LUTs", 120, 100);
        assert!(format!("{}", resource_error).contains("resource sharing"));
    }

    #[test]
    fn test_module_name_sanitization() {
        let sanitized = helpers::sanitize_module_name("123invalid-name!");
        assert!(sanitized.starts_with('_'));
        assert!(!sanitized.contains('-'));
        assert!(!sanitized.contains('!'));

        let empty_sanitized = helpers::sanitize_module_name("");
        assert_eq!(empty_sanitized, "generated_module");

        let valid_sanitized = helpers::sanitize_module_name("valid_name_123");
        assert_eq!(valid_sanitized, "valid_name_123");
    }

    #[test]
    fn test_testbench_generation_error_with_partial() {
        let partial_testbench = Some("module test(); // incomplete".to_string());
        let error = GenerationError::testbench_generation_failed(
            "behavioral".to_string(),
            "clock signal definition missing".to_string(),
            partial_testbench.clone(),
            "Testbench synthesis".to_string(),
        );

        let error_msg = format!("{}", error);
        assert!(error_msg.contains("behavioral testbench"));
        assert!(error_msg.contains("clock signal definition missing"));
        assert!(error_msg.contains("Partial testbench generated"));
        assert!(error_msg.contains("characters"));
    }
}