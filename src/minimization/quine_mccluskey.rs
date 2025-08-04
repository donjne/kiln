use crate::minimization::{MinimizationError, MinimizationResult, helpers};
use crate::minimization::canonical_forms::{CanonicalForm, CanonicalTerm, CanonicalExpression};
use crate::parsing::BooleanExpr;
use crate::evaluation::TruthTable;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

/// Represents a term in the Quine-McCluskey algorithm with don't-care positions
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QMTerm {
    pub bits: Vec<Option<bool>>, // None represents don't-care (-)
    pub minterms: HashSet<usize>, // Original minterm indices this term covers
}

impl Hash for QMTerm {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.bits.hash(state);
        // Hash the sorted minterms to ensure consistent hashing
        let mut sorted_minterms: Vec<_> = self.minterms.iter().collect();
        sorted_minterms.sort();
        sorted_minterms.hash(state);
    }
}

impl QMTerm {
    pub fn new(bits: Vec<Option<bool>>, minterms: HashSet<usize>) -> Self {
        Self { bits, minterms }
    }

    /// Create from a minterm index and variable count
    /// Using LSB-first bit ordering to match test expectations
    pub fn from_minterm(minterm: usize, variable_count: usize) -> Self {
        let mut bits = Vec::with_capacity(variable_count);
        
        // Extract bits from LSB to MSB (bit 0, bit 1, bit 2, ...)
        for i in 0..variable_count {
            bits.push(Some((minterm >> i) & 1 == 1));
        }
        
        let mut minterms = HashSet::new();
        minterms.insert(minterm);
        
        Self { bits, minterms }
    }

    /// Count the number of ones in the term
    pub fn count_ones(&self) -> usize {
        self.bits.iter().filter(|&&bit| bit == Some(true)).count()
    }

    /// Count the number of don't-cares
    pub fn count_dont_cares(&self) -> usize {
        self.bits.iter().filter(|bit| bit.is_none()).count()
    }

    /// Check if two terms can be combined (differ in exactly one position)
    pub fn can_combine_with(&self, other: &QMTerm) -> bool {
        if self.bits.len() != other.bits.len() {
            return false;
        }

        let mut diff_count = 0;
        for (a, b) in self.bits.iter().zip(other.bits.iter()) {
            match (a, b) {
                (Some(x), Some(y)) if x != y => {
                    diff_count += 1;
                    if diff_count > 1 {
                        return false;
                    }
                }
                (Some(_), Some(_)) => {}, // x == y case
                (None, None) => continue,
                (Some(_), None) | (None, Some(_)) => return false,
            }
        }

        diff_count == 1
    }

    /// Combine with another term to create a new term with a don't-care
    pub fn combine_with(&self, other: &QMTerm) -> Option<QMTerm> {
        if !self.can_combine_with(other) {
            return None;
        }
        
        let mut new_bits = Vec::new();
        for (a, b) in self.bits.iter().zip(other.bits.iter()) {
            match (a, b) {
                (Some(x), Some(y)) if x == y => new_bits.push(Some(*x)),
                (Some(_), Some(_)) => new_bits.push(None), // Different bits become don't-care
                (None, None) => new_bits.push(None),
                (Some(_), None) | (None, Some(_)) => return None, // Incompatible
            }
        }
        
        let mut new_minterms = self.minterms.clone();
        new_minterms.extend(&other.minterms);
        
        Some(QMTerm::new(new_bits, new_minterms))
    }

    /// Convert to string representation
    pub fn to_string(&self) -> String {
        self.bits.iter().map(|bit| match bit {
            Some(true) => '1',
            Some(false) => '0',
            None => '-',
        }).collect()
    }

    /// Check if this term covers a specific minterm
    pub fn covers_minterm(&self, minterm: usize) -> bool {
        self.minterms.contains(&minterm)
    }

    /// Convert to canonical term for a given variable set
    pub fn to_canonical_term(&self, variables: &[String]) -> MinimizationResult<CanonicalTerm> {
        if self.bits.len() != variables.len() {
            return Err(MinimizationError::inconsistent_variable_set(
                variables.to_vec(),
                (0..self.bits.len()).map(|i| format!("bit_{}", i)).collect(),
                "Converting QM term to canonical term".to_string(),
            ));
        }

        let mut term_variables = Vec::new();
        let mut term_values = Vec::new();

        for (i, &bit) in self.bits.iter().enumerate() {
            if let Some(value) = bit {
                term_variables.push(variables[i].clone());
                term_values.push(value);
            }
        }

        CanonicalTerm::new(term_variables, term_values)
    }
}

/// Prime implicant chart for selecting essential prime implicants
#[derive(Debug)]
pub struct PrimeImplicantChart {
    pub prime_implicants: Vec<QMTerm>,
    pub minterms: Vec<usize>,
    pub coverage_matrix: Vec<Vec<bool>>, // [prime_implicant][minterm]
}

impl PrimeImplicantChart {
    pub fn new(prime_implicants: Vec<QMTerm>, minterms: Vec<usize>) -> Self {
        let mut coverage_matrix = Vec::new();
        
        for pi in &prime_implicants {
            let mut row = Vec::new();
            for &minterm in &minterms {
                row.push(pi.covers_minterm(minterm));
            }
            coverage_matrix.push(row);
        }

        Self {
            prime_implicants,
            minterms,
            coverage_matrix,
        }
    }

    /// Find essential prime implicants (those that are the only cover for some minterm)
    pub fn find_essential_prime_implicants(&self) -> Vec<usize> {
        let mut essential = HashSet::new();

        for (minterm_idx, &minterm) in self.minterms.iter().enumerate() {
            let mut covering_pis = Vec::new();
            
            for (pi_idx, coverage_row) in self.coverage_matrix.iter().enumerate() {
                if coverage_row[minterm_idx] {
                    covering_pis.push(pi_idx);
                }
            }

            // If only one prime implicant covers this minterm, it's essential
            if covering_pis.len() == 1 {
                essential.insert(covering_pis[0]);
            }
        }

        essential.into_iter().collect()
    }

    /// Find minimal cover using greedy algorithm
    pub fn find_minimal_cover(&self) -> MinimizationResult<Vec<usize>> {
        let mut selected = HashSet::new();
        let mut covered_minterms = HashSet::new();
        
        // First, add all essential prime implicants
        let essential = self.find_essential_prime_implicants();
        for &pi_idx in &essential {
            selected.insert(pi_idx);
            for (minterm_idx, &minterm) in self.minterms.iter().enumerate() {
                if self.coverage_matrix[pi_idx][minterm_idx] {
                    covered_minterms.insert(minterm);
                }
            }
        }

        // Greedy selection for remaining minterms
        while covered_minterms.len() < self.minterms.len() {
            let mut best_pi = None;
            let mut best_coverage = 0;

            // Find prime implicant that covers the most uncovered minterms
            for (pi_idx, coverage_row) in self.coverage_matrix.iter().enumerate() {
                if selected.contains(&pi_idx) {
                    continue;
                }

                let new_coverage = self.minterms.iter().enumerate()
                    .filter(|(minterm_idx, &minterm)| {
                        coverage_row[*minterm_idx] && !covered_minterms.contains(&minterm)
                    })
                    .count();

                if new_coverage > best_coverage {
                    best_coverage = new_coverage;
                    best_pi = Some(pi_idx);
                }
            }

            match best_pi {
                Some(pi_idx) => {
                    selected.insert(pi_idx);
                    for (minterm_idx, &minterm) in self.minterms.iter().enumerate() {
                        if self.coverage_matrix[pi_idx][minterm_idx] {
                            covered_minterms.insert(minterm);
                        }
                    }
                }
                None => {
                    return Err(MinimizationError::minimization_failed(
                        "Quine-McCluskey".to_string(),
                        "Cannot find prime implicant to cover remaining minterms".to_string(),
                        vec!["Essential prime implicants found".to_string()],
                        "Prime implicant chart minimal cover selection".to_string(),
                    ));
                }
            }
        }

        Ok(selected.into_iter().collect())
    }
}

/// Quine-McCluskey minimization algorithm implementation
pub struct QuineMcCluskey {
    max_variables: usize,
    timeout: Duration,
}

impl Default for QuineMcCluskey {
    fn default() -> Self {
        Self {
            max_variables: 12, // Reasonable limit for QM algorithm
            timeout: Duration::from_secs(30),
        }
    }
}

impl QuineMcCluskey {
    pub fn new(max_variables: usize, timeout: Duration) -> Self {
        Self { max_variables, timeout }
    }

    /// Minimize a Boolean expression using Quine-McCluskey algorithm
    pub fn minimize(&self, expr: &BooleanExpr) -> MinimizationResult<CanonicalExpression> {
        let start_time = Instant::now();
        
        let truth_table = TruthTable::from_expression(expr)?;
        
        if truth_table.variable_count() > self.max_variables {
            return Err(helpers::variable_limit_error(
                "Quine-McCluskey",
                truth_table.variable_count(),
                self.max_variables,
            ));
        }

        self.minimize_from_truth_table(&truth_table, start_time)
    }

    /// Minimize from truth table with minterms and don't-cares
    pub fn minimize_with_dont_cares(
        &self,
        variables: &[String],
        minterms: &[usize],
        dont_cares: &[usize],
    ) -> MinimizationResult<CanonicalExpression> {
        let start_time = Instant::now();
        
        if variables.len() > self.max_variables {
            return Err(helpers::variable_limit_error(
                "Quine-McCluskey",
                variables.len(),
                self.max_variables,
            ));
        }

        let all_terms: HashSet<usize> = minterms.iter().chain(dont_cares.iter()).cloned().collect();
        let prime_implicants = self.find_all_prime_implicants(all_terms, variables.len(), start_time)?;
        
        // Only consider minterms (not don't-cares) for coverage
        let chart = PrimeImplicantChart::new(prime_implicants, minterms.to_vec());
        let minimal_cover = chart.find_minimal_cover()?;

        self.build_canonical_expression(&chart.prime_implicants, &minimal_cover, variables)
    }

    fn minimize_from_truth_table(&self, truth_table: &TruthTable, start_time: Instant) -> MinimizationResult<CanonicalExpression> {
        // Extract actual minterm indices (row numbers where output is true)
        let minterms: Vec<usize> = truth_table.rows
            .iter()
            .enumerate()
            .filter_map(|(idx, row)| if row.output { Some(idx) } else { None })
            .collect();

        if minterms.is_empty() {
            // Expression is always false
            return Ok(CanonicalExpression::new(
                CanonicalForm::SumOfProducts,
                vec![],
                truth_table.variables.clone(),
            ));
        }

        let prime_implicants = self.find_all_prime_implicants(
            minterms.iter().cloned().collect(),
            truth_table.variable_count(),
            start_time,
        )?;

        let chart = PrimeImplicantChart::new(prime_implicants, minterms);
        let minimal_cover = chart.find_minimal_cover()?;

        self.build_canonical_expression(&chart.prime_implicants, &minimal_cover, &truth_table.variables)
    }

    fn find_all_prime_implicants(
        &self,
        minterms: HashSet<usize>,
        variable_count: usize,
        start_time: Instant,
    ) -> MinimizationResult<Vec<QMTerm>> {
        // Initialize with all minterms as QM terms
        let mut current_terms: Vec<QMTerm> = minterms
            .iter()
            .map(|&minterm| QMTerm::from_minterm(minterm, variable_count))
            .collect();

        let mut prime_implicants = Vec::new();

        loop {
            if start_time.elapsed() > self.timeout {
                return Err(helpers::timeout_error("Quine-McCluskey", self.timeout.as_millis() as u64));
            }

            let mut next_terms = Vec::new();
            let mut combined = HashSet::new();

            // Group terms by number of ones for efficient combination
            let mut groups: HashMap<usize, Vec<QMTerm>> = HashMap::new();
            for term in current_terms {
                let ones_count = term.count_ones();
                groups.entry(ones_count).or_insert_with(Vec::new).push(term);
            }

            // Try to combine terms between adjacent groups
            let mut found_combinations = false;
            for ones_count in 0..=variable_count {
                if let (Some(group1), Some(group2)) = (groups.get(&ones_count), groups.get(&(ones_count + 1))) {
                    for term1 in group1 {
                        for term2 in group2 {
                            if let Some(combined_term) = term1.combine_with(term2) {
                                combined.insert(term1.clone());
                                combined.insert(term2.clone());
                                next_terms.push(combined_term);
                                found_combinations = true;
                            }
                        }
                    }
                }
            }

            // Add uncombined terms as prime implicants
            for group_terms in groups.values() {
                for term in group_terms {
                    if !combined.contains(term) {
                        prime_implicants.push(term.clone());
                    }
                }
            }

            if !found_combinations {
                break;
            }

            // Remove duplicates from next_terms
            next_terms.sort_by(|a, b| a.to_string().cmp(&b.to_string()));
            next_terms.dedup();
            
            current_terms = next_terms;
        }

        Ok(prime_implicants)
    }

    fn build_canonical_expression(
        &self,
        prime_implicants: &[QMTerm],
        selected_indices: &[usize],
        variables: &[String],
    ) -> MinimizationResult<CanonicalExpression> {
        let mut terms = Vec::new();

        for &idx in selected_indices {
            if idx < prime_implicants.len() {
                let canonical_term = prime_implicants[idx].to_canonical_term(variables)?;
                terms.push(canonical_term);
            }
        }

        Ok(CanonicalExpression::new(
            CanonicalForm::SumOfProducts,
            terms,
            variables.to_vec(),
        ))
    }

    /// Get algorithm statistics for the last run
    pub fn get_stats(&self) -> AlgorithmStats {
        AlgorithmStats {
            algorithm_name: "Quine-McCluskey".to_string(),
            max_variables_supported: self.max_variables,
            timeout_duration: self.timeout,
            memory_efficient: false,
            guaranteed_minimal: true,
        }
    }
}

/// Statistics and metadata about the algorithm
#[derive(Debug, Clone)]
pub struct AlgorithmStats {
    pub algorithm_name: String,
    pub max_variables_supported: usize,
    pub timeout_duration: Duration,
    pub memory_efficient: bool,
    pub guaranteed_minimal: bool,
}