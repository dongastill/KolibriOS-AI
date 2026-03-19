//! MemoryCell gRPC Service Implementation

use crate::memory_manager::MemoryManager;
use kolibrios_cells_common::proto::memory_cell_service_server::MemoryCellService;
use kolibrios_cells_common::proto::{
    AllocateRequest, AllocateResponse, CellHealthStatus, CellMetrics, DeallocateRequest,
    DeallocateResponse, MemoryMetrics, MemoryMetricsRequest,
};
use kolibrios_cells_common::CellMetricsRegistry;
use prometheus::{Gauge, IntGauge};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;
use tonic::{Request, Response, Status};

pub struct MemoryCellServiceImpl {
    cell_id: String,
    manager: Arc<Mutex<MemoryManager>>,
    metrics_registry: CellMetricsRegistry,
    used_bytes_gauge: Gauge,
    free_bytes_gauge: Gauge,
    allocation_count_gauge: IntGauge,
    fragmentation_gauge: Gauge,
}

impl MemoryCellServiceImpl {
    pub fn new(cell_id: &str, total_bytes: u64) -> Self {
        let metrics_registry = CellMetricsRegistry::new("memory", cell_id);

        let used_bytes_gauge =
            Gauge::new("used_bytes", "Currently used bytes").expect("gauge creation");
        let free_bytes_gauge =
            Gauge::new("free_bytes", "Currently free bytes").expect("gauge creation");
        let allocation_count_gauge =
            IntGauge::new("active_allocations", "Number of active allocations")
                .expect("gauge creation");
        let fragmentation_gauge = Gauge::new("fragmentation_ratio", "Memory fragmentation ratio")
            .expect("gauge creation");

        metrics_registry
            .registry
            .register(Box::new(used_bytes_gauge.clone()))
            .expect("register");
        metrics_registry
            .registry
            .register(Box::new(free_bytes_gauge.clone()))
            .expect("register");
        metrics_registry
            .registry
            .register(Box::new(allocation_count_gauge.clone()))
            .expect("register");
        metrics_registry
            .registry
            .register(Box::new(fragmentation_gauge.clone()))
            .expect("register");

        free_bytes_gauge.set(total_bytes as f64);

        MemoryCellServiceImpl {
            cell_id: cell_id.to_string(),
            manager: Arc::new(Mutex::new(MemoryManager::new(total_bytes))),
            metrics_registry,
            used_bytes_gauge,
            free_bytes_gauge,
            allocation_count_gauge,
            fragmentation_gauge,
        }
    }

    fn update_prometheus_metrics(&self, mgr: &MemoryManager) {
        self.used_bytes_gauge.set(mgr.used_bytes() as f64);
        self.free_bytes_gauge.set(mgr.free_bytes() as f64);
        self.allocation_count_gauge
            .set(mgr.allocation_count() as i64);
        self.fragmentation_gauge.set(mgr.fragmentation_ratio());

        let health = self.compute_health(mgr);
        self.metrics_registry.health_gauge.set(health as i64);
    }

    fn compute_health(&self, mgr: &MemoryManager) -> CellHealthStatus {
        let utilization = mgr.utilization();
        if utilization > 0.95 {
            CellHealthStatus::Critical
        } else if utilization > 0.80 {
            CellHealthStatus::Degraded
        } else {
            CellHealthStatus::Healthy
        }
    }

    fn timestamp_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }
}

#[tonic::async_trait]
impl MemoryCellService for MemoryCellServiceImpl {
    async fn allocate(
        &self,
        request: Request<AllocateRequest>,
    ) -> Result<Response<AllocateResponse>, Status> {
        let req = request.into_inner();
        let mut mgr = self.manager.lock().await;

        match mgr.allocate(req.size_bytes, &req.label) {
            Ok(block) => {
                self.update_prometheus_metrics(&mgr);
                Ok(Response::new(AllocateResponse {
                    success: true,
                    block_id: block.id,
                    offset: block.offset,
                    size_bytes: block.size,
                    message: format!("Allocated {} bytes as block {}", block.size, block.id),
                }))
            }
            Err(e) => Ok(Response::new(AllocateResponse {
                success: false,
                block_id: 0,
                offset: 0,
                size_bytes: 0,
                message: e,
            })),
        }
    }

    async fn deallocate(
        &self,
        request: Request<DeallocateRequest>,
    ) -> Result<Response<DeallocateResponse>, Status> {
        let req = request.into_inner();
        let mut mgr = self.manager.lock().await;

        match mgr.deallocate(req.block_id) {
            Ok(freed) => {
                self.update_prometheus_metrics(&mgr);
                Ok(Response::new(DeallocateResponse {
                    success: true,
                    freed_bytes: freed,
                    message: format!("Freed {freed} bytes from block {}", req.block_id),
                }))
            }
            Err(e) => Ok(Response::new(DeallocateResponse {
                success: false,
                freed_bytes: 0,
                message: e,
            })),
        }
    }

    async fn get_metrics(
        &self,
        _request: Request<MemoryMetricsRequest>,
    ) -> Result<Response<MemoryMetrics>, Status> {
        let mgr = self.manager.lock().await;
        self.update_prometheus_metrics(&mgr);

        Ok(Response::new(MemoryMetrics {
            total_bytes: mgr.total_bytes(),
            used_bytes: mgr.used_bytes(),
            free_bytes: mgr.free_bytes(),
            allocation_count: mgr.allocation_count(),
            fragmentation_ratio: mgr.fragmentation_ratio(),
            health: self.compute_health(&mgr).into(),
        }))
    }

    async fn report_metrics(
        &self,
        _request: Request<MemoryMetricsRequest>,
    ) -> Result<Response<CellMetrics>, Status> {
        let mgr = self.manager.lock().await;
        self.update_prometheus_metrics(&mgr);

        let mut metrics_map = HashMap::new();
        metrics_map.insert("total_bytes".to_string(), mgr.total_bytes() as f64);
        metrics_map.insert("used_bytes".to_string(), mgr.used_bytes() as f64);
        metrics_map.insert("free_bytes".to_string(), mgr.free_bytes() as f64);
        metrics_map.insert(
            "allocation_count".to_string(),
            mgr.allocation_count() as f64,
        );
        metrics_map.insert("fragmentation_ratio".to_string(), mgr.fragmentation_ratio());
        metrics_map.insert("utilization".to_string(), mgr.utilization());

        Ok(Response::new(CellMetrics {
            cell_id: self.cell_id.clone(),
            cell_type: "memory".to_string(),
            health: self.compute_health(&mgr).into(),
            timestamp_ms: Self::timestamp_ms(),
            metrics: metrics_map,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_allocate_via_service() {
        let svc = MemoryCellServiceImpl::new("test-mem", 1024);
        let req = Request::new(AllocateRequest {
            size_bytes: 256,
            label: "test".to_string(),
        });
        let resp = svc.allocate(req).await.unwrap().into_inner();
        assert!(resp.success);
        assert_eq!(resp.block_id, 1);
        assert_eq!(resp.size_bytes, 256);
    }

    #[tokio::test]
    async fn test_deallocate_via_service() {
        let svc = MemoryCellServiceImpl::new("test-mem", 1024);
        // Allocate first
        let req = Request::new(AllocateRequest {
            size_bytes: 256,
            label: "test".to_string(),
        });
        let alloc_resp = svc.allocate(req).await.unwrap().into_inner();
        assert!(alloc_resp.success);

        // Then deallocate
        let req = Request::new(DeallocateRequest {
            block_id: alloc_resp.block_id,
        });
        let dealloc_resp = svc.deallocate(req).await.unwrap().into_inner();
        assert!(dealloc_resp.success);
        assert_eq!(dealloc_resp.freed_bytes, 256);
    }

    #[tokio::test]
    async fn test_get_metrics_via_service() {
        let svc = MemoryCellServiceImpl::new("test-mem", 1024);
        let req = Request::new(MemoryMetricsRequest {});
        let resp = svc.get_metrics(req).await.unwrap().into_inner();
        assert_eq!(resp.total_bytes, 1024);
        assert_eq!(resp.used_bytes, 0);
        assert_eq!(resp.free_bytes, 1024);
    }

    #[tokio::test]
    async fn test_report_metrics_via_service() {
        let svc = MemoryCellServiceImpl::new("test-mem", 1024);
        let req = Request::new(MemoryMetricsRequest {});
        let resp = svc.report_metrics(req).await.unwrap().into_inner();
        assert_eq!(resp.cell_id, "test-mem");
        assert_eq!(resp.cell_type, "memory");
        assert!(resp.metrics.contains_key("total_bytes"));
    }
}
