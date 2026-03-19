//! KolibriOS AI Living Cell Architecture - Common Types and gRPC Definitions
//!
//! This crate provides shared types, traits, and generated gRPC code
//! for inter-cell communication in the KolibriOS AI system.

pub mod proto {
    tonic::include_proto!("kolibrios.cells");
}

use prometheus::{Gauge, IntGauge, Registry};
use std::sync::Arc;
use tokio::sync::RwLock;

// Re-export key proto types
pub use proto::*;

/// Cell lifecycle states matching the architecture design.
#[derive(Debug, Clone, PartialEq)]
pub enum CellState {
    Created,
    Initializing,
    Running,
    Suspended,
    Degraded,
    Critical,
    Recovering,
    Restarting,
    Terminating,
    Terminated,
}

impl std::fmt::Display for CellState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CellState::Created => write!(f, "Created"),
            CellState::Initializing => write!(f, "Initializing"),
            CellState::Running => write!(f, "Running"),
            CellState::Suspended => write!(f, "Suspended"),
            CellState::Degraded => write!(f, "Degraded"),
            CellState::Critical => write!(f, "Critical"),
            CellState::Recovering => write!(f, "Recovering"),
            CellState::Restarting => write!(f, "Restarting"),
            CellState::Terminating => write!(f, "Terminating"),
            CellState::Terminated => write!(f, "Terminated"),
        }
    }
}

/// Common metrics registry for Prometheus integration.
#[derive(Clone)]
pub struct CellMetricsRegistry {
    pub registry: Registry,
    pub health_gauge: IntGauge,
    pub uptime_gauge: Gauge,
}

impl CellMetricsRegistry {
    pub fn new(cell_type: &str, cell_id: &str) -> Self {
        let registry = Registry::new_custom(
            Some(format!("kolibrios_{cell_type}")),
            Some([("cell_id".to_string(), cell_id.to_string())].into()),
        )
        .expect("Failed to create metrics registry");

        let health_gauge = IntGauge::new(
            "health_status",
            "Cell health status (0=healthy, 1=degraded, 2=critical, 3=recovering)",
        )
        .expect("Failed to create health gauge");
        let uptime_gauge = Gauge::new("uptime_seconds", "Cell uptime in seconds")
            .expect("Failed to create uptime gauge");

        registry
            .register(Box::new(health_gauge.clone()))
            .expect("Failed to register health gauge");
        registry
            .register(Box::new(uptime_gauge.clone()))
            .expect("Failed to register uptime gauge");

        CellMetricsRegistry {
            registry,
            health_gauge,
            uptime_gauge,
        }
    }
}

/// Base trait for all living cells.
pub trait LivingCell: Send + Sync {
    fn cell_id(&self) -> &str;
    fn cell_type(&self) -> &str;
    fn state(&self) -> CellState;
    fn health_status(&self) -> CellHealthStatus;
}

/// Shared cell context holding common state.
#[derive(Debug)]
pub struct CellContext {
    pub id: String,
    pub cell_type: String,
    pub state: CellState,
    pub health: CellHealthStatus,
}

impl CellContext {
    pub fn new(id: &str, cell_type: &str) -> Self {
        CellContext {
            id: id.to_string(),
            cell_type: cell_type.to_string(),
            state: CellState::Created,
            health: CellHealthStatus::Healthy,
        }
    }
}

/// Thread-safe shared cell context.
pub type SharedCellContext = Arc<RwLock<CellContext>>;

pub fn new_shared_context(id: &str, cell_type: &str) -> SharedCellContext {
    Arc::new(RwLock::new(CellContext::new(id, cell_type)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cell_context_creation() {
        let ctx = CellContext::new("mem-001", "memory");
        assert_eq!(ctx.id, "mem-001");
        assert_eq!(ctx.cell_type, "memory");
        assert_eq!(ctx.state, CellState::Created);
        assert_eq!(ctx.health, CellHealthStatus::Healthy);
    }

    #[test]
    fn test_cell_state_display() {
        assert_eq!(CellState::Running.to_string(), "Running");
        assert_eq!(CellState::Degraded.to_string(), "Degraded");
    }

    #[test]
    fn test_metrics_registry_creation() {
        let registry = CellMetricsRegistry::new("memory", "test-001");
        registry.health_gauge.set(0);
        assert_eq!(registry.health_gauge.get(), 0);
    }
}
