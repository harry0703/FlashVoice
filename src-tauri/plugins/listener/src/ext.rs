use std::future::Future;

use flashvoice_audio::cpal::traits::{DeviceTrait, HostTrait};
pub trait ListenerPluginExt<R: tauri::Runtime> {
    fn list_microphone_devices(&self) -> impl Future<Output = Result<Vec<String>, crate::Error>>;

    fn get_state(&self) -> impl Future<Output = crate::fsm::State>;
    fn stop_session(&self) -> impl Future<Output = ()>;
    fn start_session(
        &self,
        session_id: impl Into<String>,
        config: crate::commands::SessionConfig,
    ) -> impl Future<Output = ()>;
    fn pause_session(&self) -> impl Future<Output = ()>;
    fn resume_session(&self) -> impl Future<Output = ()>;
}

impl<R: tauri::Runtime, T: tauri::Manager<R>> ListenerPluginExt<R> for T {
    #[tracing::instrument(skip_all)]
    fn list_microphone_devices(&self) -> impl Future<Output = Result<Vec<String>, crate::Error>> {
        async move {
            let host = flashvoice_audio::cpal::default_host();
            let devices = host.input_devices()?;
            Ok(devices.filter_map(|d| d.name().ok()).collect())
        }
    }

    #[tracing::instrument(skip_all)]
    fn get_state(&self) -> impl Future<Output = crate::fsm::State> {
        async move {
            let state = self.state::<crate::SharedState>();
            let guard = state.lock().await;
            guard.fsm.state().clone()
        }
    }

    #[tracing::instrument(skip_all)]
    fn start_session(
        &self,
        session_id: impl Into<String>,
        config: crate::commands::SessionConfig,
    ) -> impl Future<Output = ()> {
        let session_id = session_id.into();
        tracing::info!("[listener] start session: {}", session_id);
        async move {
            let state = self.state::<crate::SharedState>();

            {
                let mut guard = state.lock().await;
                let event = crate::fsm::StateEvent::Start(session_id, config);
                guard.fsm.handle(&event).await;
            }
        }
    }

    #[tracing::instrument(skip_all)]
    fn stop_session(&self) -> impl Future<Output = ()> {
        async move {
            let state = self.state::<crate::SharedState>();

            {
                let mut guard = state.lock().await;
                let event = crate::fsm::StateEvent::Stop;
                guard.fsm.handle(&event).await;
            }
        }
    }

    #[tracing::instrument(skip_all)]
    fn pause_session(&self) -> impl Future<Output = ()> {
        async move {
            let state = self.state::<crate::SharedState>();

            {
                let mut guard = state.lock().await;
                let event = crate::fsm::StateEvent::Pause;
                guard.fsm.handle(&event).await;
            }
        }
    }

    #[tracing::instrument(skip_all)]
    fn resume_session(&self) -> impl Future<Output = ()> {
        async move {
            let state = self.state::<crate::SharedState>();

            {
                let mut guard = state.lock().await;
                let event = crate::fsm::StateEvent::Resume;
                guard.fsm.handle(&event).await;
            }
        }
    }
}
