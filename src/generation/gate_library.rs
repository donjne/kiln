use crate::generation::{GenerationError, GenerationResult};
use std::collections::HashMap;

/// Represents the characteristics of a gate in a technology library
#[derive(Debug, Clone, PartialEq)]
pub struct GateInfo {
    pub name: String,
    pub input_count: usize,
    pub function_type: GateFunction,
    pub propagation_delay: f64,  // in nanoseconds
    pub area_cost: f64,          // relative area units
    pub power_consumption: f64,  // in microwatts
    pub drive_strength: u32,     // driving capability
    pub supported_voltages: Vec<f64>,
    pub temperature_range: (f64, f64), // min, max in Celsius
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GateFunction {
    And,
    Or,
    Not,
    Nand,
    Nor,
    Xor,
    Xnor,
    Buffer,
    Inverter,
    Mux,
    Latch,
    FlipFlop,
    TriState,
    Custom(String),
}

impl GateInfo {
    pub fn new(
        name: String,
        input_count: usize,
        function_type: GateFunction,
        propagation_delay: f64,
        area_cost: f64,
        power_consumption: f64,
    ) -> Self {
        Self {
            name,
            input_count,
            function_type,
            propagation_delay,
            area_cost,
            power_consumption,
            drive_strength: 1,
            supported_voltages: vec![1.8, 3.3, 5.0],
            temperature_range: (-40.0, 85.0),
        }
    }

    /// Check if this gate can implement the required function
    pub fn supports_function(&self, required_function: &GateFunction) -> bool {
        match (&self.function_type, required_function) {
            (a, b) if a == b => true,
            (GateFunction::Nand, GateFunction::And) => true, // NAND + inverter = AND
            (GateFunction::Nor, GateFunction::Or) => true,   // NOR + inverter = OR
            (GateFunction::Not, GateFunction::Inverter) => true,
            (GateFunction::Inverter, GateFunction::Not) => true,
            _ => false,
        }
    }

    /// Calculate delay for specific loading conditions
    pub fn calculate_delay(&self, load_capacitance: f64) -> f64 {
        let base_delay = self.propagation_delay;
        let load_factor = load_capacitance / (self.drive_strength as f64);
        base_delay * (1.0 + load_factor * 0.1)
    }

    /// Get implementation cost (area + power weighted)
    pub fn implementation_cost(&self, area_weight: f64, power_weight: f64) -> f64 {
        self.area_cost * area_weight + self.power_consumption * power_weight
    }
}

/// Technology library containing available gates and their characteristics
#[derive(Debug, Clone)]
pub struct GateLibrary {
    pub name: String,
    pub version: String,
    pub process_node: String,
    pub gates: HashMap<String, GateInfo>,
    pub default_voltage: f64,
    pub default_temperature: f64,
}

impl GateLibrary {
    pub fn new(name: String, version: String, process_node: String) -> Self {
        Self {
            name,
            version,
            process_node,
            gates: HashMap::new(),
            default_voltage: 1.8,
            default_temperature: 25.0,
        }
    }

    /// Add a gate to the library
    pub fn add_gate(&mut self, gate: GateInfo) -> GenerationResult<()> {
        if self.gates.contains_key(&gate.name) {
            return Err(GenerationError::port_mapping_conflict(
                gate.name.clone(),
                vec![self.gates.get(&gate.name).unwrap().name.clone()],
                "Use a different gate name or remove existing gate first".to_string(),
                format!("Adding gate to {} library", self.name),
            ));
        }
        
        self.gates.insert(gate.name.clone(), gate);
        Ok(())
    }

    /// Find the best gate for a specific function
    pub fn find_best_gate(
        &self,
        function: &GateFunction,
        input_count: usize,
        optimization_target: OptimizationTarget,
    ) -> Option<&GateInfo> {
        let candidates: Vec<&GateInfo> = self.gates.values()
            .filter(|gate| gate.supports_function(function) && gate.input_count >= input_count)
            .collect();

        if candidates.is_empty() {
            return None;
        }

        match optimization_target {
            OptimizationTarget::Speed => {
                candidates.into_iter().min_by(|a, b| {
                    a.propagation_delay.partial_cmp(&b.propagation_delay).unwrap()
                })
            }
            OptimizationTarget::Area => {
                candidates.into_iter().min_by(|a, b| {
                    a.area_cost.partial_cmp(&b.area_cost).unwrap()
                })
            }
            OptimizationTarget::Power => {
                candidates.into_iter().min_by(|a, b| {
                    a.power_consumption.partial_cmp(&b.power_consumption).unwrap()
                })
            }
            OptimizationTarget::Balanced => {
                candidates.into_iter().min_by(|a, b| {
                    let cost_a = a.implementation_cost(0.4, 0.3) + a.propagation_delay * 0.3;
                    let cost_b = b.implementation_cost(0.4, 0.3) + b.propagation_delay * 0.3;
                    cost_a.partial_cmp(&cost_b).unwrap()
                })
            }
        }
    }

    /// Get all gates that support a specific function
    pub fn get_compatible_gates(&self, function: &GateFunction) -> Vec<&GateInfo> {
        self.gates.values()
            .filter(|gate| gate.supports_function(function))
            .collect()
    }

    /// Check if library can implement all required functions
    pub fn supports_functions(&self, required_functions: &[GateFunction]) -> bool {
        required_functions.iter().all(|func| {
            self.gates.values().any(|gate| gate.supports_function(func))
        })
    }

    /// Get library statistics
    pub fn get_statistics(&self) -> LibraryStatistics {
        let mut function_counts = HashMap::new();
        let mut total_area = 0.0;
        let mut total_power = 0.0;
        let mut min_delay: f64 = f64::MAX;
        let mut max_delay: f64 = 0.0;

        for gate in self.gates.values() {
            *function_counts.entry(gate.function_type.clone()).or_insert(0) += 1;
            total_area += gate.area_cost;
            total_power += gate.power_consumption;
            min_delay = min_delay.min(gate.propagation_delay);
            max_delay = max_delay.max(gate.propagation_delay);
        }

        LibraryStatistics {
            total_gates: self.gates.len(),
            function_distribution: function_counts,
            average_area: if !self.gates.is_empty() { total_area / self.gates.len() as f64 } else { 0.0 },
            average_power: if !self.gates.is_empty() { total_power / self.gates.len() as f64 } else { 0.0 },
            delay_range: (min_delay, max_delay),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum OptimizationTarget {
    Speed,      // Minimize delay
    Area,       // Minimize area
    Power,      // Minimize power
    Balanced,   // Balance all factors
}

#[derive(Debug)]
pub struct LibraryStatistics {
    pub total_gates: usize,
    pub function_distribution: HashMap<GateFunction, usize>,
    pub average_area: f64,
    pub average_power: f64,
    pub delay_range: (f64, f64),
}

/// Technology mapper that maps Boolean functions to physical gates
#[derive(Debug)]
pub struct TechnologyMapper {
    pub library: GateLibrary,
    pub optimization_target: OptimizationTarget,
    pub max_fan_in: usize,
    pub max_fan_out: usize,
}

impl TechnologyMapper {
    pub fn new(library: GateLibrary, optimization_target: OptimizationTarget) -> Self {
        Self {
            library,
            optimization_target,
            max_fan_in: 8,
            max_fan_out: 16,
        }
    }

    /// Map a logical function to a physical gate
    pub fn map_function(
        &self,
        function: GateFunction,
        input_count: usize,
    ) -> GenerationResult<MappingResult> {
        if input_count > self.max_fan_in {
            return Err(GenerationError::unsupported_expression_structure(
                "High fan-in logic".to_string(),
                format!("{}-input {} gate", input_count, format!("{:?}", function)),
                vec![
                    "Break into smaller gates".to_string(),
                    "Use tree structure".to_string(),
                    "Consider LUT-based implementation".to_string(),
                ],
                format!("Technology mapping with max fan-in {}", self.max_fan_in),
            ));
        }

        match self.library.find_best_gate(&function, input_count, self.optimization_target) {
            Some(gate) => {
                let mapping = if gate.input_count == input_count {
                    MappingStrategy::Direct(gate.clone())
                } else {
                    MappingStrategy::Decomposed(self.decompose_function(&function, input_count, gate)?)
                };

                Ok(MappingResult {
                    strategy: mapping,
                    estimated_delay: gate.propagation_delay,
                    estimated_area: gate.area_cost,
                    estimated_power: gate.power_consumption,
                })
            }
            None => {
                let available_functions: Vec<String> = self.library.gates.values()
                    .map(|g| format!("{:?}", g.function_type))
                    .collect();

                Err(GenerationError::unsupported_gate_type(
                    format!("{:?}", function),
                    self.library.name.clone(),
                    available_functions,
                    "Technology mapping phase".to_string(),
                ))
            }
        }
    }

    fn decompose_function(
        &self,
        function: &GateFunction,
        required_inputs: usize,
        available_gate: &GateInfo,
    ) -> GenerationResult<Vec<GateMapping>> {
        let mut mappings = Vec::new();
        
        match function {
            GateFunction::And | GateFunction::Or => {
                // Tree decomposition for wide gates
                let mut current_inputs = required_inputs;
                let gate_capacity = available_gate.input_count;
                
                while current_inputs > gate_capacity {
                    let gates_needed = (current_inputs + gate_capacity - 1) / gate_capacity;
                    for i in 0..gates_needed {
                        let inputs_for_this_gate = if i == gates_needed - 1 {
                            current_inputs - i * gate_capacity
                        } else {
                            gate_capacity
                        };
                        
                        mappings.push(GateMapping {
                            gate: available_gate.clone(),
                            input_connections: (0..inputs_for_this_gate).collect(),
                            output_name: format!("level_{}_gate_{}", mappings.len() / gates_needed, i),
                        });
                    }
                    current_inputs = gates_needed;
                }
                
                // Final level gate
                mappings.push(GateMapping {
                    gate: available_gate.clone(),
                    input_connections: (0..current_inputs).collect(),
                    output_name: "final_output".to_string(),
                });
            }
            _ => {
                return Err(GenerationError::technology_mapping_failed(
                    format!("{}-input {:?} function", required_inputs, function),
                    self.library.name.clone(),
                    "Function decomposition not implemented".to_string(),
                    vec!["Use direct mapping".to_string()],
                    "Complex function decomposition".to_string(),
                ));
            }
        }

        Ok(mappings)
    }

    /// Estimate total implementation cost
    pub fn estimate_implementation_cost(&self, mappings: &[MappingResult]) -> ImplementationCost {
        let total_area: f64 = mappings.iter().map(|m| m.estimated_area).sum();
        let total_power: f64 = mappings.iter().map(|m| m.estimated_power).sum();
        let critical_path_delay: f64 = mappings.iter().map(|m| m.estimated_delay).sum();
        let gate_count: usize = mappings.len();

        ImplementationCost {
            total_area,
            total_power,
            critical_path_delay,
            gate_count,
            efficiency_score: self.calculate_efficiency_score(total_area, total_power, critical_path_delay),
        }
    }

    fn calculate_efficiency_score(&self, area: f64, power: f64, delay: f64) -> f64 {
        // Simple efficiency metric (lower is better)
        let normalized_area = area / 100.0;
        let normalized_power = power / 1000.0;
        let normalized_delay = delay / 10.0;
        
        1.0 / (1.0 + normalized_area + normalized_power + normalized_delay)
    }
}

#[derive(Debug, Clone)]
pub struct MappingResult {
    pub strategy: MappingStrategy,
    pub estimated_delay: f64,
    pub estimated_area: f64,
    pub estimated_power: f64,
}

#[derive(Debug, Clone)]
pub enum MappingStrategy {
    Direct(GateInfo),
    Decomposed(Vec<GateMapping>),
    LutBased(LutMapping),
}

#[derive(Debug, Clone)]
pub struct GateMapping {
    pub gate: GateInfo,
    pub input_connections: Vec<usize>,
    pub output_name: String,
}

#[derive(Debug, Clone)]
pub struct LutMapping {
    pub lut_size: usize,
    pub truth_table: Vec<bool>,
    pub input_mapping: Vec<String>,
}

#[derive(Debug)]
pub struct ImplementationCost {
    pub total_area: f64,
    pub total_power: f64,
    pub critical_path_delay: f64,
    pub gate_count: usize,
    pub efficiency_score: f64,
}

/// Predefined standard gate libraries
pub mod standard_libraries {
    use super::*;

    /// Create a basic CMOS gate library
    pub fn create_basic_cmos_library() -> GateLibrary {
        let mut library = GateLibrary::new(
            "Basic_CMOS".to_string(),
            "1.0".to_string(),
            "180nm".to_string(),
        );

        // Basic gates
        library.add_gate(GateInfo::new("AND2".to_string(), 2, GateFunction::And, 0.8, 4.0, 12.0)).unwrap();
        library.add_gate(GateInfo::new("OR2".to_string(), 2, GateFunction::Or, 0.9, 4.2, 13.0)).unwrap();
        library.add_gate(GateInfo::new("NOT".to_string(), 1, GateFunction::Not, 0.4, 2.0, 8.0)).unwrap();
        library.add_gate(GateInfo::new("NAND2".to_string(), 2, GateFunction::Nand, 0.6, 3.0, 10.0)).unwrap();
        library.add_gate(GateInfo::new("NOR2".to_string(), 2, GateFunction::Nor, 0.7, 3.2, 11.0)).unwrap();

        library
    }

    /// Create a high-performance gate library
    pub fn create_high_performance_library() -> GateLibrary {
        let mut library = GateLibrary::new(
            "HighPerf_CMOS".to_string(),
            "2.0".to_string(),
            "65nm".to_string(),
        );

        // Faster gates with higher power consumption
        library.add_gate(GateInfo::new("AND2_HP".to_string(), 2, GateFunction::And, 0.3, 6.0, 25.0)).unwrap();
        library.add_gate(GateInfo::new("OR2_HP".to_string(), 2, GateFunction::Or, 0.35, 6.2, 27.0)).unwrap();
        library.add_gate(GateInfo::new("NOT_HP".to_string(), 1, GateFunction::Not, 0.15, 3.0, 15.0)).unwrap();
        library.add_gate(GateInfo::new("XOR2_HP".to_string(), 2, GateFunction::Xor, 0.5, 8.0, 35.0)).unwrap();

        // Multi-input gates
        library.add_gate(GateInfo::new("AND4_HP".to_string(), 4, GateFunction::And, 0.6, 12.0, 45.0)).unwrap();
        library.add_gate(GateInfo::new("OR4_HP".to_string(), 4, GateFunction::Or, 0.7, 12.5, 48.0)).unwrap();

        library
    }

    /// Create a low-power gate library
    pub fn create_low_power_library() -> GateLibrary {
        let mut library = GateLibrary::new(
            "LowPower_CMOS".to_string(),
            "1.5".to_string(),
            "90nm".to_string(),
        );

        // Power-optimized gates
        library.add_gate(GateInfo::new("AND2_LP".to_string(), 2, GateFunction::And, 1.2, 3.5, 5.0)).unwrap();
        library.add_gate(GateInfo::new("OR2_LP".to_string(), 2, GateFunction::Or, 1.3, 3.7, 5.2)).unwrap();
        library.add_gate(GateInfo::new("NOT_LP".to_string(), 1, GateFunction::Not, 0.8, 1.8, 3.0)).unwrap();
        library.add_gate(GateInfo::new("NAND2_LP".to_string(), 2, GateFunction::Nand, 1.0, 2.8, 4.5)).unwrap();

        library
    }

    /// Create an FPGA-style LUT library
    pub fn create_fpga_lut_library() -> GateLibrary {
        let mut library = GateLibrary::new(
            "FPGA_LUT".to_string(),
            "1.0".to_string(),
            "28nm_FPGA".to_string(),
        );

        // LUT-based implementation
        library.add_gate(GateInfo::new("LUT4".to_string(), 4, GateFunction::Custom("LUT4".to_string()), 1.0, 8.0, 20.0)).unwrap();
        library.add_gate(GateInfo::new("LUT6".to_string(), 6, GateFunction::Custom("LUT6".to_string()), 1.2, 12.0, 30.0)).unwrap();

        // FPGA-specific elements
        library.add_gate(GateInfo::new("CARRY4".to_string(), 4, GateFunction::Custom("CARRY".to_string()), 0.8, 6.0, 15.0)).unwrap();
        library.add_gate(GateInfo::new("MUXF7".to_string(), 2, GateFunction::Mux, 0.6, 4.0, 12.0)).unwrap();

        library
    }
}