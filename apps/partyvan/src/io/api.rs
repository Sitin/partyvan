pub enum LocalEvent {
    Mute(String),
    UnMute(String),
}
pub enum RemoteEvent {
    Register(String),
    Deregister(String),
}

pub(super) type LocalEventSender = tokio_mpmc::Sender<LocalEvent>;
pub(super) type LocalEventReceiver = tokio_mpmc::Receiver<LocalEvent>;

pub(super) type RemoteEventReceiver = tokio_mpmc::Receiver<RemoteEvent>;
pub(super) type RemoteEventSender = tokio_mpmc::Sender<RemoteEvent>;

pub struct ApiHandler {
    local_tx: tokio_mpmc::Sender<LocalEvent>,
    remote_rx: tokio_mpmc::Receiver<RemoteEvent>,
}

impl ApiHandler {
    pub(super) fn new(local_tx: LocalEventSender, remote_rx: RemoteEventReceiver) -> Self {
        ApiHandler {
            local_tx,
            remote_rx,
        }
    }
}

pub(super) fn make_local_events_channel() -> (LocalEventSender, LocalEventReceiver) {
    tokio_mpmc::channel(256)
}

pub(super) fn make_remote_events_channel() -> (RemoteEventSender, RemoteEventReceiver) {
    tokio_mpmc::channel(256)
}
