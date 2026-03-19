//! Living Cell Architecture
//!
//! Cells are autonomous, self-healing units that communicate through
//! well-defined interfaces via the microkernel's IPC.

/// Represents the health status of a cell.
#[derive(Debug, Clone, PartialEq)]
pub enum CellHealth {
    Healthy,
    Degraded,
    Critical,
    Recovering,
}

/// Represents a living cell in the KolibriOS AI system.
#[derive(Debug)]
pub struct Cell {
    pub id: u64,
    pub name: String,
    pub health: CellHealth,
}

impl Cell {
    /// Create a new cell with the given name.
    pub fn new(id: u64, name: &str) -> Self {
        Cell {
            id,
            name: name.to_string(),
            health: CellHealth::Healthy,
        }
    }

    /// Check the health status of this cell.
    pub fn check_health(&self) -> &CellHealth {
        &self.health
    }

    /// Attempt self-healing when the cell is in a degraded state.
    pub fn self_heal(&mut self) {
        if self.health == CellHealth::Degraded || self.health == CellHealth::Critical {
            self.health = CellHealth::Recovering;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_creation() {
        let cell = Cell::new(1, "test-cell");
        assert_eq!(cell.id, 1);
        assert_eq!(cell.name, "test-cell");
        assert_eq!(*cell.check_health(), CellHealth::Healthy);
    }

    #[test]
    fn test_cell_self_heal() {
        let mut cell = Cell::new(1, "test-cell");
        cell.health = CellHealth::Degraded;
        cell.self_heal();
        assert_eq!(*cell.check_health(), CellHealth::Recovering);
    }
}
