//! Treadmill data source for the control loop: `treadmill::BleWorker` from the core (Bluetooth
//! through btleplug or the simulator, same driver contract). This only starts the worker on the
//! Tauri runtime and receives its events without blocking the loop.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::mpsc;
use walklevel_core::treadmill::{
    BleWorker, BtleplugBackend, Clock, ProfileRegistry, StopNow, WorkerEvent,
};

pub struct TreadmillSource {
    worker: BleWorker,
    events: Mutex<mpsc::UnboundedReceiver<WorkerEvent>>,
}

impl TreadmillSource {
    /// Worker on the Tauri runtime; `clock` is the frame clock (the same one as in the loop).
    pub fn spawn(registry: ProfileRegistry, clock: Clock) -> Self {
        let handle = tauri::async_runtime::handle();
        let runtime = handle.inner().clone();
        let (worker, events) =
            BleWorker::spawn(&runtime, Arc::new(BtleplugBackend::new()), registry, clock);
        Self {
            worker,
            events: Mutex::new(events),
        }
    }

    pub fn worker(&self) -> &BleWorker {
        &self.worker
    }

    /// Events since the last frame.
    pub fn events(&self) -> Vec<WorkerEvent> {
        let mut rx = self.events.lock().unwrap_or_else(|p| p.into_inner());
        let mut out = Vec::new();
        while let Ok(e) = rx.try_recv() {
            out.push(e);
        }
        out
    }

    /// Stops the belt when quitting (blocks for at most `timeout`).
    pub fn stop_belt_now(&self, timeout: Duration) -> StopNow {
        let worker = self.worker.clone();
        tauri::async_runtime::block_on(async move { worker.stop_belt_now(timeout).await })
    }

    pub fn shutdown(&self) {
        let worker = self.worker.clone();
        tauri::async_runtime::block_on(
            async move { worker.shutdown(Duration::from_secs(4)).await },
        );
    }
}
