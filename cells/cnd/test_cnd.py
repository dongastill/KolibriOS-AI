"""Tests for the CND Orchestrator."""

import time

from cnd_orchestrator import (
    CellCommand,
    CellHealthStatus,
    CellMetrics,
    CndOrchestrator,
    CommandResponse,
    CommandType,
)


def test_cnd_creation():
    cnd = CndOrchestrator("test-cnd")
    assert cnd.cnd_id == "test-cnd"
    assert len(cnd.registered_cells) == 0


def test_receive_metrics():
    cnd = CndOrchestrator("test-cnd")
    metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={"utilization": 0.5},
    )
    cnd.receive_metrics(metrics)
    assert "mem-001" in cnd.registered_cells


def test_evaluate_healthy_system():
    cnd = CndOrchestrator("test-cnd")
    metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={"utilization": 0.3},
    )
    cnd.receive_metrics(metrics)
    commands = cnd.evaluate_and_act()
    assert len(commands) == 0  # No commands needed for healthy system


def test_evaluate_high_memory():
    cnd = CndOrchestrator("test-cnd")
    metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.DEGRADED,
        timestamp_ms=int(time.time() * 1000),
        metrics={"utilization": 0.85},
    )
    cnd.receive_metrics(metrics)
    commands = cnd.evaluate_and_act()
    assert len(commands) >= 1
    assert any(c.command_type == CommandType.HEALTH_CHECK for c in commands)


def test_evaluate_critical_memory():
    cnd = CndOrchestrator("test-cnd")
    metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.CRITICAL,
        timestamp_ms=int(time.time() * 1000),
        metrics={"utilization": 0.97},
    )
    cnd.receive_metrics(metrics)
    commands = cnd.evaluate_and_act()
    assert len(commands) >= 1
    assert any(c.command_type == CommandType.DEALLOCATE_MEMORY for c in commands)


def test_evaluate_high_cpu():
    cnd = CndOrchestrator("test-cnd")
    metrics = CellMetrics(
        cell_id="proc-001",
        cell_type="processor",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={"cpu_utilization": 0.85, "queued_tasks": 5},
    )
    cnd.receive_metrics(metrics)
    commands = cnd.evaluate_and_act()
    assert len(commands) >= 1
    assert any(c.command_type == CommandType.ADJUST_PRIORITY for c in commands)


def test_dispatch_command():
    cnd = CndOrchestrator("test-cnd")
    cmd = CellCommand(
        command_id="cmd-000001",
        target_cell_id="mem-001",
        command_type=CommandType.HEALTH_CHECK,
        parameters={"reason": "test"},
    )
    response = cnd.dispatch_command(cmd)
    assert response.success
    assert len(cnd.command_history) == 1


def test_system_status():
    cnd = CndOrchestrator("test-cnd")
    status = cnd.get_system_status()
    assert status["cnd_id"] == "test-cnd"
    assert status["registered_cells"] == 0


def test_multiple_cells():
    cnd = CndOrchestrator("test-cnd")
    mem_metrics = CellMetrics(
        cell_id="mem-001",
        cell_type="memory",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={"utilization": 0.5},
    )
    proc_metrics = CellMetrics(
        cell_id="proc-001",
        cell_type="processor",
        health=CellHealthStatus.HEALTHY,
        timestamp_ms=int(time.time() * 1000),
        metrics={"cpu_utilization": 0.4, "queued_tasks": 0},
    )
    cnd.receive_metrics(mem_metrics)
    cnd.receive_metrics(proc_metrics)
    assert len(cnd.registered_cells) == 2
    commands = cnd.evaluate_and_act()
    assert len(commands) == 0  # Both healthy


if __name__ == "__main__":
    test_cnd_creation()
    test_receive_metrics()
    test_evaluate_healthy_system()
    test_evaluate_high_memory()
    test_evaluate_critical_memory()
    test_evaluate_high_cpu()
    test_dispatch_command()
    test_system_status()
    test_multiple_cells()
    print("All CND tests passed!")
