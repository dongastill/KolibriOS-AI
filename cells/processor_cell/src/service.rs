//! ProcessorCell gRPC Service Implementation

use crate::processor_manager::ProcessorManager;
use kolibrios_cells_common::proto::processor_cell_service_server::ProcessorCellService;
use kolibrios_cells_common::proto::{
    CellHealthStatus, CellMetrics, ProcessorMetrics, ProcessorMetricsRequest, TaskRequest,
    TaskResponse, TaskState as ProtoTaskState, TaskStatusRequest, TaskStatusResponse,
};
use kolibrios_cells_common::CellMetricsRegistry;
use prometheus::{Gauge, IntGauge};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;
use tonic::{Request, Response, Status};

use crate::processor_manager::TaskState;

pub struct ProcessorCellServiceImpl {
    cell_id: String,
    manager: Arc<Mutex<ProcessorManager>>,
    metrics_registry: CellMetricsRegistry,
    cpu_utilization_gauge: Gauge,
    active_cores_gauge: IntGauge,
    queued_tasks_gauge: IntGauge,
    completed_tasks_gauge: IntGauge,
}

impl ProcessorCellServiceImpl {
    pub fn new(cell_id: &str, num_cores: u32) -> Self {
        let metrics_registry = CellMetricsRegistry::new("processor", cell_id);

        let cpu_utilization_gauge =
            Gauge::new("cpu_utilization", "CPU utilization ratio").expect("gauge creation");
        let active_cores_gauge =
            IntGauge::new("active_cores", "Number of active cores").expect("gauge creation");
        let queued_tasks_gauge =
            IntGauge::new("queued_tasks", "Number of queued tasks").expect("gauge creation");
        let completed_tasks_gauge =
            IntGauge::new("completed_tasks", "Total completed tasks").expect("gauge creation");

        metrics_registry
            .registry
            .register(Box::new(cpu_utilization_gauge.clone()))
            .expect("register");
        metrics_registry
            .registry
            .register(Box::new(active_cores_gauge.clone()))
            .expect("register");
        metrics_registry
            .registry
            .register(Box::new(queued_tasks_gauge.clone()))
            .expect("register");
        metrics_registry
            .registry
            .register(Box::new(completed_tasks_gauge.clone()))
            .expect("register");

        ProcessorCellServiceImpl {
            cell_id: cell_id.to_string(),
            manager: Arc::new(Mutex::new(ProcessorManager::new(num_cores))),
            metrics_registry,
            cpu_utilization_gauge,
            active_cores_gauge,
            queued_tasks_gauge,
            completed_tasks_gauge,
        }
    }

    fn update_prometheus_metrics(&self, mgr: &ProcessorManager) {
        self.cpu_utilization_gauge.set(mgr.cpu_utilization());
        self.active_cores_gauge.set(mgr.active_cores() as i64);
        self.queued_tasks_gauge.set(mgr.queued_tasks() as i64);
        self.completed_tasks_gauge.set(mgr.completed_tasks() as i64);

        let health = self.compute_health(mgr);
        self.metrics_registry.health_gauge.set(health as i64);
    }

    fn compute_health(&self, mgr: &ProcessorManager) -> CellHealthStatus {
        let utilization = mgr.cpu_utilization();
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
impl ProcessorCellService for ProcessorCellServiceImpl {
    async fn submit_task(
        &self,
        request: Request<TaskRequest>,
    ) -> Result<Response<TaskResponse>, Status> {
        let req = request.into_inner();
        let mut mgr = self.manager.lock().await;

        let accepted = mgr.submit_task(
            &req.task_id,
            &req.task_name,
            req.priority,
            req.estimated_cycles,
        );
        self.update_prometheus_metrics(&mgr);

        Ok(Response::new(TaskResponse {
            accepted,
            task_id: req.task_id.clone(),
            message: if accepted {
                format!("Task {} accepted", req.task_id)
            } else {
                format!("Task {} rejected (duplicate ID)", req.task_id)
            },
        }))
    }

    async fn get_task_status(
        &self,
        request: Request<TaskStatusRequest>,
    ) -> Result<Response<TaskStatusResponse>, Status> {
        let req = request.into_inner();
        let mgr = self.manager.lock().await;

        match mgr.get_task(&req.task_id) {
            Some(task) => {
                let progress = if task.estimated_cycles > 0 {
                    (task.cycles_used as f64 / task.estimated_cycles as f64) * 100.0
                } else {
                    0.0
                };

                let state = match task.state {
                    TaskState::Queued => ProtoTaskState::Queued,
                    TaskState::Running => ProtoTaskState::Running,
                    TaskState::Completed => ProtoTaskState::Completed,
                    TaskState::Failed => ProtoTaskState::Failed,
                };

                Ok(Response::new(TaskStatusResponse {
                    task_id: task.id.clone(),
                    state: state.into(),
                    progress_percent: progress,
                    cycles_used: task.cycles_used,
                }))
            }
            None => Err(Status::not_found(format!("Task {} not found", req.task_id))),
        }
    }

    async fn get_metrics(
        &self,
        _request: Request<ProcessorMetricsRequest>,
    ) -> Result<Response<ProcessorMetrics>, Status> {
        let mgr = self.manager.lock().await;
        self.update_prometheus_metrics(&mgr);

        Ok(Response::new(ProcessorMetrics {
            total_cores: mgr.total_cores(),
            active_cores: mgr.active_cores(),
            cpu_utilization: mgr.cpu_utilization(),
            queued_tasks: mgr.queued_tasks(),
            completed_tasks: mgr.completed_tasks(),
            failed_tasks: mgr.failed_tasks(),
            health: self.compute_health(&mgr).into(),
        }))
    }

    async fn report_metrics(
        &self,
        _request: Request<ProcessorMetricsRequest>,
    ) -> Result<Response<CellMetrics>, Status> {
        let mgr = self.manager.lock().await;
        self.update_prometheus_metrics(&mgr);

        let mut metrics_map = HashMap::new();
        metrics_map.insert("total_cores".to_string(), mgr.total_cores() as f64);
        metrics_map.insert("active_cores".to_string(), mgr.active_cores() as f64);
        metrics_map.insert("cpu_utilization".to_string(), mgr.cpu_utilization());
        metrics_map.insert("queued_tasks".to_string(), mgr.queued_tasks() as f64);
        metrics_map.insert("completed_tasks".to_string(), mgr.completed_tasks() as f64);
        metrics_map.insert("failed_tasks".to_string(), mgr.failed_tasks() as f64);

        Ok(Response::new(CellMetrics {
            cell_id: self.cell_id.clone(),
            cell_type: "processor".to_string(),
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
    async fn test_submit_task_via_service() {
        let svc = ProcessorCellServiceImpl::new("test-proc", 4);
        let req = Request::new(TaskRequest {
            task_id: "t1".to_string(),
            task_name: "test-task".to_string(),
            priority: 1,
            estimated_cycles: 1000,
        });
        let resp = svc.submit_task(req).await.unwrap().into_inner();
        assert!(resp.accepted);
        assert_eq!(resp.task_id, "t1");
    }

    #[tokio::test]
    async fn test_get_task_status_via_service() {
        let svc = ProcessorCellServiceImpl::new("test-proc", 4);
        let req = Request::new(TaskRequest {
            task_id: "t1".to_string(),
            task_name: "test-task".to_string(),
            priority: 1,
            estimated_cycles: 1000,
        });
        svc.submit_task(req).await.unwrap();

        let status_req = Request::new(TaskStatusRequest {
            task_id: "t1".to_string(),
        });
        let resp = svc.get_task_status(status_req).await.unwrap().into_inner();
        assert_eq!(resp.task_id, "t1");
        assert_eq!(resp.state, ProtoTaskState::Running as i32);
    }

    #[tokio::test]
    async fn test_get_metrics_via_service() {
        let svc = ProcessorCellServiceImpl::new("test-proc", 4);
        let req = Request::new(ProcessorMetricsRequest {});
        let resp = svc.get_metrics(req).await.unwrap().into_inner();
        assert_eq!(resp.total_cores, 4);
        assert_eq!(resp.active_cores, 0);
    }

    #[tokio::test]
    async fn test_report_metrics_via_service() {
        let svc = ProcessorCellServiceImpl::new("test-proc", 4);
        let req = Request::new(ProcessorMetricsRequest {});
        let resp = svc.report_metrics(req).await.unwrap().into_inner();
        assert_eq!(resp.cell_id, "test-proc");
        assert_eq!(resp.cell_type, "processor");
        assert!(resp.metrics.contains_key("total_cores"));
    }
}
