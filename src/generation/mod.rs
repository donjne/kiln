pub mod errors;
pub mod gate_library;
pub mod verilog_generator;
pub mod vhdl_generator;
pub mod testbench_generator;
pub mod timing_analysis;
pub mod area_estimation;

pub use errors::{GenerationError, GenerationErrorKind, GenerationResult, helpers};
pub use gate_library::{GateLibrary, GateInfo, GateFunction, OptimizationTarget, TechnologyMapper};
pub use verilog_generator::{VerilogGenerator, VerilogStyle};
pub use vhdl_generator::{VhdlGenerator, VhdlStyle};
pub use testbench_generator::{TestbenchGenerator, TestStrategy, TestVector, TestbenchConfig, HdlFormat};
pub use timing_analysis::{TimingAnalyzer, TimingReport, TimingViolation};
pub use area_estimation::{AreaEstimator, AreaReport, AreaOptimization};
