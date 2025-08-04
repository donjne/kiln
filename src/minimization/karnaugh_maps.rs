use crate::minimization::{MinimizationError, MinimizationResult, helpers};
use crate::minimization::canonical_forms::{CanonicalForm, CanonicalTerm, CanonicalExpression};
use crate::parsing::BooleanExpr;
use crate::evaluation::TruthTable;
use std::collections::HashSet;
use std::fmt;

/// Represents a cell position in a Karnaugh Map
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KMapPosition {
    pub row: usize,
    pub col: usize,
}

impl KMapPosition {
    pub fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }
}

/// Represents a rectangular group in a Karnaugh Map
#[derive(Debug, Clone, PartialEq)]
pub struct KMapGroup {
    pub positions: HashSet<KMapPosition>,
    pub variables: Vec<String>,
    pub fixed_values: Vec<Option<bool>>, // None = don't care, Some(bool) = fixed value
    pub is_essential: bool,
}

impl KMapGroup {
    pub fn new(positions: HashSet<KMapPosition>, variables: Vec<String>) -> Self {
        Self {
            positions,
            variables: variables.clone(),
            fixed_values: vec![None; variables.len()],
            is_essential: false,
        }
    }

    /// Get the size of this group (number of cells)
    pub fn size(&self) -> usize {
        self.positions.len()
    }

    /// Check if this is a valid power-of-2 rectangular group
    pub fn is_valid_rectangular_group(&self, kmap: &KarnaughMap) -> bool {
        if self.positions.is_empty() {
            return false;
        }

        // Group size must be a power of 2
        let size = self.size();
        if !size.is_power_of_two() {
            return false;
        }

        // Check if positions form a rectangle (considering wraparound)
        self.is_rectangular_with_wraparound(kmap)
    }

    fn is_rectangular_with_wraparound(&self, kmap: &KarnaughMap) -> bool {
        if self.positions.len() <= 1 {
            return true;
        }

        let positions_vec: Vec<KMapPosition> = self.positions.iter().cloned().collect();
        
        // For 2D K-map, check if it forms a valid rectangle with possible wraparound
        let rows: HashSet<usize> = positions_vec.iter().map(|p| p.row).collect();
        let cols: HashSet<usize> = positions_vec.iter().map(|p| p.col).collect();

        // Check row continuity (with wraparound)
        let row_continuous = self.is_continuous_with_wraparound(&rows, kmap.rows);
        let col_continuous = self.is_continuous_with_wraparound(&cols, kmap.cols);

        row_continuous && col_continuous
    }

    fn is_continuous_with_wraparound(&self, indices: &HashSet<usize>, max_size: usize) -> bool {
        if indices.is_empty() {
            return true;
        }

        let mut sorted_indices: Vec<usize> = indices.iter().cloned().collect();
        sorted_indices.sort();

        // Check for normal continuity first
        if self.is_continuous(&sorted_indices) {
            return true;
        }

        // Check for wraparound continuity
        if sorted_indices.len() >= 2 {
            let first = sorted_indices[0];
            let last = sorted_indices[sorted_indices.len() - 1];
            
            // Wraparound case: starts at 0 and ends at max_size-1
            if first == 0 && last == max_size - 1 {
                // Check if middle elements (if any) are continuous from start
                let middle: Vec<usize> = sorted_indices[1..sorted_indices.len()-1].to_vec();
                return middle.is_empty() || self.is_continuous_from_start(&middle);
            }
        }

        false
    }

    fn is_continuous(&self, sorted_indices: &[usize]) -> bool {
        if sorted_indices.len() <= 1 {
            return true;
        }

        for i in 1..sorted_indices.len() {
            if sorted_indices[i] != sorted_indices[i-1] + 1 {
                return false;
            }
        }
        true
    }

    fn is_continuous_from_start(&self, indices: &[usize]) -> bool {
        for (i, &idx) in indices.iter().enumerate() {
            if idx != i + 1 {
                return false;
            }
        }
        true
    }

    /// Convert this group to a canonical term
    pub fn to_canonical_term(&self) -> MinimizationResult<CanonicalTerm> {
        let mut term_variables = Vec::new();
        let mut term_values = Vec::new();

        for (i, &fixed_value) in self.fixed_values.iter().enumerate() {
            if let Some(value) = fixed_value {
                if i < self.variables.len() {
                    term_variables.push(self.variables[i].clone());
                    term_values.push(value);
                }
            }
        }

        CanonicalTerm::new(term_variables, term_values)
    }

    /// Calculate the literal count (number of non-don't-care variables)
    pub fn literal_count(&self) -> usize {
        self.fixed_values.iter().filter(|v| v.is_some()).count()
    }
}

/// Karnaugh Map representation for up to 4 variables
#[derive(Debug, Clone)]
pub struct KarnaughMap {
    pub variables: Vec<String>,
    pub values: Vec<Vec<bool>>, // [row][col]
    pub rows: usize,
    pub cols: usize,
    pub row_variables: Vec<String>,
    pub col_variables: Vec<String>,
}

impl KarnaughMap {
    /// Create a K-map from a truth table
    pub fn from_truth_table(truth_table: &TruthTable) -> MinimizationResult<Self> {
        let var_count = truth_table.variable_count();
        
        if var_count > 4 {
            return Err(helpers::variable_limit_error(
                "Karnaugh-Map",
                var_count,
                4,
            ));
        }

        if var_count == 0 {
            return Err(MinimizationError::empty_expression(
                "Karnaugh-Map generation".to_string(),
                "Cannot create K-map from expression with no variables".to_string(),
            ));
        }

        let (rows, cols, row_vars, col_vars) = Self::determine_layout(var_count, &truth_table.variables);
        let mut values = vec![vec![false; cols]; rows];

        // Fill the K-map using Gray code ordering
        for row in truth_table.rows.iter() {
            let (kmap_row, kmap_col) = Self::truth_table_to_kmap_position(&row.inputs, var_count);
            if kmap_row < rows && kmap_col < cols {
                values[kmap_row][kmap_col] = row.output;
            }
        }

        Ok(Self {
            variables: truth_table.variables.clone(),
            values,
            rows,
            cols,
            row_variables: row_vars,
            col_variables: col_vars,
        })
    }

    pub fn determine_layout(var_count: usize, variables: &[String]) -> (usize, usize, Vec<String>, Vec<String>) {
        match var_count {
            1 => (1, 2, vec![], variables.to_vec()),
            2 => (2, 2, variables[0..1].to_vec(), variables[1..2].to_vec()),
            3 => (2, 4, variables[0..1].to_vec(), variables[1..3].to_vec()),
            4 => (4, 4, variables[0..2].to_vec(), variables[2..4].to_vec()),
            _ => unreachable!(),
        }
    }

    pub fn truth_table_to_kmap_position(inputs: &[bool], var_count: usize) -> (usize, usize) {
        match var_count {
            1 => (0, if inputs[0] { 1 } else { 0 }),
            2 => {
                let row = if inputs[0] { 1 } else { 0 };
                let col = if inputs[1] { 1 } else { 0 };
                (row, col)
            }
            3 => {
                let row = if inputs[0] { 1 } else { 0 };
                let col = Self::binary_to_gray_2bit([inputs[1], inputs[2]]);
                (row, col)
            }
            4 => {
                let row = Self::binary_to_gray_2bit([inputs[0], inputs[1]]);
                let col = Self::binary_to_gray_2bit([inputs[2], inputs[3]]);
                (row, col)
            }
            _ => (0, 0),
        }
    }

    pub fn binary_to_gray_2bit(binary: [bool; 2]) -> usize {
        // Gray code ordering: 00, 01, 11, 10
        match (binary[0], binary[1]) {
            (false, false) => 0, // 00
            (false, true) => 1,  // 01
            (true, true) => 2,   // 11
            (true, false) => 3,  // 10
        }
    }

    /// Get the value at a specific position
    pub fn get_value(&self, pos: KMapPosition) -> Option<bool> {
        if pos.row < self.rows && pos.col < self.cols {
            Some(self.values[pos.row][pos.col])
        } else {
            None
        }
    }

    /// Find all possible groups of 1s in the K-map
    pub fn find_all_groups(&self) -> Vec<KMapGroup> {
        let mut groups = Vec::new();
        let true_positions = self.get_true_positions();

        // Try all possible power-of-2 sized rectangular groups
        for &size in &[1, 2, 4, 8, 16] {
            if size > true_positions.len() {
                break;
            }
            
            let size_groups = self.find_groups_of_size(size, &true_positions);
            groups.extend(size_groups);
        }

        // Sort groups by size (larger groups first for better minimization)
        groups.sort_by(|a, b| b.size().cmp(&a.size()));
        groups
    }

    pub fn get_true_positions(&self) -> HashSet<KMapPosition> {
        let mut positions = HashSet::new();
        for row in 0..self.rows {
            for col in 0..self.cols {
                if self.values[row][col] {
                    positions.insert(KMapPosition::new(row, col));
                }
            }
        }
        positions
    }

    pub fn find_groups_of_size(&self, size: usize, true_positions: &HashSet<KMapPosition>) -> Vec<KMapGroup> {
        let mut groups = Vec::new();

        // Generate all possible rectangular groups of the given size
        for start_row in 0..self.rows {
            for start_col in 0..self.cols {
                let possible_groups = self.generate_rectangles_from_position(start_row, start_col, size);
                
                for group_positions in possible_groups {
                    // Check if all positions in the group are true (1s)
                    if group_positions.iter().all(|pos| true_positions.contains(pos)) {
                        let mut group = KMapGroup::new(group_positions, self.variables.clone());
                        self.calculate_group_implications(&mut group);
                        
                        if group.is_valid_rectangular_group(self) {
                            groups.push(group);
                        }
                    }
                }
            }
        }

        groups.sort_by(|a, b| {
            // Convert to something comparable, like the size first, then positions
            match a.positions.len().cmp(&b.positions.len()) {
                std::cmp::Ordering::Equal => {
                    // If they are the same size, compare by first position 
                    let a_first = a.positions.iter().next();
                    let b_first = b.positions.iter().next();
                    a_first.cmp(&b_first)
                }
                other => other,
            }
        });
        groups.dedup_by(|a, b| a.positions == b.positions);

        groups
    }

    pub fn generate_rectangles_from_position(&self, start_row: usize, start_col: usize, size: usize) -> Vec<HashSet<KMapPosition>> {
        let mut rectangles = Vec::new();

        // Try different rectangle dimensions that multiply to the target size
        for height in 1..=size {
            if size % height == 0 {
                let width = size / height;
                
                // Generate rectangle with wraparound
                let rect = self.generate_rectangle_with_wraparound(start_row, start_col, height, width);
                if rect.len() == size {
                    rectangles.push(rect);
                }
            }
        }

        rectangles
    }

    pub fn generate_rectangle_with_wraparound(&self, start_row: usize, start_col: usize, height: usize, width: usize) -> HashSet<KMapPosition> {
        let mut positions = HashSet::new();

        for h in 0..height {
            for w in 0..width {
                let row = (start_row + h) % self.rows;
                let col = (start_col + w) % self.cols;
                positions.insert(KMapPosition::new(row, col));
            }
        }

        positions
    }

    pub fn calculate_group_implications(&self, group: &mut KMapGroup) {
        // Analyze which variables are constant across all positions in the group
        group.fixed_values = vec![None; self.variables.len()];

        // For each variable, check if it has the same value across all group positions
        for (var_idx, _) in self.variables.iter().enumerate() {
            let values_for_var: HashSet<bool> = group.positions.iter()
                .map(|pos| self.get_variable_value_at_position(*pos, var_idx))
                .collect();

            if values_for_var.len() == 1 {
                // Variable has constant value across the group
                group.fixed_values[var_idx] = values_for_var.into_iter().next();
            }
        }
    }

    pub fn get_variable_value_at_position(&self, pos: KMapPosition, var_index: usize) -> bool {
        // Convert K-map position back to variable assignment
        let inputs = self.kmap_position_to_inputs(pos);
        if var_index < inputs.len() {
            inputs[var_index]
        } else {
            false
        }
    }

    pub fn kmap_position_to_inputs(&self, pos: KMapPosition) -> Vec<bool> {
        let var_count = self.variables.len();
        
        match var_count {
            1 => vec![pos.col == 1],
            2 => vec![pos.row == 1, pos.col == 1],
            3 => {
                let row_bit = pos.row == 1;
                let [col_bit1, col_bit0] = Self::gray_to_binary_2bit(pos.col);
                vec![row_bit, col_bit1, col_bit0]
            }
            4 => {
                let [row_bit1, row_bit0] = Self::gray_to_binary_2bit(pos.row);
                let [col_bit1, col_bit0] = Self::gray_to_binary_2bit(pos.col);
                vec![row_bit1, row_bit0, col_bit1, col_bit0]
            }
            _ => vec![],
        }
    }

    pub fn gray_to_binary_2bit(gray_index: usize) -> [bool; 2] {
        match gray_index {
            0 => [false, false], // 00
            1 => [false, true],  // 01
            2 => [true, true],   // 11
            3 => [true, false],  // 10
            _ => [false, false],
        }
    }
}

impl fmt::Display for KarnaughMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Print column headers
        write!(f, "    ")?;
        for col in 0..self.cols {
            write!(f, " {} ", col)?;
        }
        writeln!(f)?;

        // Print separator
        write!(f, "   +")?;
        for _ in 0..self.cols {
            write!(f, "---")?;
        }
        writeln!(f, "+")?;

        // Print rows with values
        for row in 0..self.rows {
            write!(f, " {} |", row)?;
            for col in 0..self.cols {
                let value = if self.values[row][col] { "1" } else { "0" };
                write!(f, " {} ", value)?;
            }
            writeln!(f, "|")?;
        }

        // Print bottom separator
        write!(f, "   +")?;
        for _ in 0..self.cols {
            write!(f, "---")?;
        }
        writeln!(f, "+")?;

        Ok(())
    }
}

/// Karnaugh Map minimization algorithm
pub struct KarnaughMapMinimizer {
    max_variables: usize,
}

impl Default for KarnaughMapMinimizer {
    fn default() -> Self {
        Self { max_variables: 4 }
    }
}

impl KarnaughMapMinimizer {
    pub fn new(max_variables: usize) -> Self {
        Self {
            max_variables: max_variables.min(4), // K-maps only practical up to 4 variables
        }
    }

    /// Minimize a Boolean expression using Karnaugh maps
    pub fn minimize(&self, expr: &BooleanExpr) -> MinimizationResult<CanonicalExpression> {
        let truth_table = TruthTable::from_expression(expr)?;
        
        if truth_table.variable_count() > self.max_variables {
            return Err(helpers::variable_limit_error(
                "Karnaugh-Map",
                truth_table.variable_count(),
                self.max_variables,
            ));
        }

        let kmap = KarnaughMap::from_truth_table(&truth_table)?;
        self.minimize_from_kmap(&kmap)
    }

   pub fn minimize_from_kmap(&self, kmap: &KarnaughMap) -> MinimizationResult<CanonicalExpression> {
        let all_groups = kmap.find_all_groups();
        let essential_groups = self.find_essential_prime_implicants(&all_groups, kmap);
        let minimal_cover = self.find_minimal_cover(&all_groups, &essential_groups, kmap)?;

        let mut terms = Vec::new();
        for &group_idx in &minimal_cover {
            if group_idx < all_groups.len() {
                let canonical_term = all_groups[group_idx].to_canonical_term()?;
                terms.push(canonical_term);
            }
        }

        Ok(CanonicalExpression::new(
            CanonicalForm::SumOfProducts,
            terms,
            kmap.variables.clone(),
        ))
    }

    pub fn find_essential_prime_implicants(&self, groups: &[KMapGroup], kmap: &KarnaughMap) -> Vec<usize> {
        let true_positions = kmap.get_true_positions();
        let mut essential = Vec::new();

        for true_pos in &true_positions {
            let covering_groups: Vec<usize> = groups.iter()
                .enumerate()
                .filter(|(_, group)| group.positions.contains(true_pos))
                .map(|(idx, _)| idx)
                .collect();

            if covering_groups.len() == 1 {
                let group_idx = covering_groups[0];
                if !essential.contains(&group_idx) {
                    essential.push(group_idx);
                }
            }
        }

        essential
    }

    pub fn find_minimal_cover(&self, groups: &[KMapGroup], essential: &[usize], kmap: &KarnaughMap) -> MinimizationResult<Vec<usize>> {
        let mut cover = essential.to_vec();
        let mut covered_positions: HashSet<KMapPosition> = HashSet::new();

        for &group_idx in essential {
            if group_idx < groups.len() {
                covered_positions.extend(&groups[group_idx].positions);
            }
        }

        let true_positions = kmap.get_true_positions();

        // Greedy selection for remaining positions
        while covered_positions.len() < true_positions.len() {
            let mut best_group = None;
            let mut best_new_coverage = 0;

            for (group_idx, group) in groups.iter().enumerate() {
                if cover.contains(&group_idx) {
                    continue;
                }

                let new_coverage = group.positions.iter()
                    .filter(|pos| true_positions.contains(pos) && !covered_positions.contains(pos))
                    .count();

                if new_coverage > best_new_coverage {
                    best_new_coverage = new_coverage;
                    best_group = Some(group_idx);
                }
            }

            match best_group {
                Some(group_idx) => {
                    cover.push(group_idx);
                    covered_positions.extend(&groups[group_idx].positions);
                }
                None => {
                    return Err(MinimizationError::minimization_failed(
                        "Karnaugh-Map".to_string(),
                        "Cannot find groups to cover all true positions".to_string(),
                        vec!["Essential groups identified".to_string()],
                        "K-map minimal cover selection".to_string(),
                    ));
                }
            }
        }

        Ok(cover)
    }

    /// Generate visual representation of the minimization
    pub fn get_minimization_steps(&self, expr: &BooleanExpr) -> MinimizationResult<Vec<String>> {
        let truth_table = TruthTable::from_expression(expr)?;
        let kmap = KarnaughMap::from_truth_table(&truth_table)?;
        
        let mut steps = Vec::new();
        steps.push("1. Generated Karnaugh Map from truth table".to_string());
        steps.push(format!("   K-map:\n{}", kmap));
        
        let all_groups = kmap.find_all_groups();
        steps.push(format!("2. Found {} possible groups", all_groups.len()));
        
        let essential = self.find_essential_prime_implicants(&all_groups, &kmap);
        steps.push(format!("3. Identified {} essential prime implicants", essential.len()));
        
        let minimal_cover = self.find_minimal_cover(&all_groups, &essential, &kmap)?;
        steps.push(format!("4. Selected minimal cover with {} groups", minimal_cover.len()));
        
        Ok(steps)
    }
}

