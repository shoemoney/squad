//! Temporary integration seam until RoomHandle is available.
//!
//! The adapter must open OneShot with dispatch disabled for commit_only. It must
//! never start work and then cancel it to implement --no-wait. Progress must be
//! computed from durable request/work/contest identities, including accounting,
//! never inferred from a quiet feed or presence alone.
use serde::Serialize;
use squad_protocol::{parser::ParseContext, *};
use std::future::Future;
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub struct RoomError {
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
}
impl std::fmt::Display for RoomError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}
impl std::error::Error for RoomError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    AwaitingHuman,
    Running,
    Succeeded,
    Failed,
}

pub enum Admission {
    Submitted(Box<RequestResult>),
    Stopped(u8),
}

impl Admission {
    pub fn submitted(result: RequestResult) -> Self {
        Self::Submitted(Box::new(result))
    }
}

/// Mirror of RoomHandle; the final three projection hooks bridge the temporary
/// absence of RoomState and its authoritative request progress projection.
pub trait RoomApi {
    type State: Serialize;
    fn startup_checks(&self) -> Option<squad_core::ping::PingReport> {
        None
    }
    fn submit(&self, request: Request) -> impl Future<Output = RequestResult>;
    fn submit_commit_only(&self, request: Request) -> impl Future<Output = RequestResult> {
        self.submit(request)
    }
    fn submit_admitted(
        &self,
        request: Request,
        args: &crate::args::Send,
        _output: &mut crate::output::Output<'_>,
    ) -> impl Future<Output = Result<Admission, RoomError>> {
        async move {
            if args.max_usd.is_some() {
                return Err(RoomError {code:ErrorCode::COST_UNKNOWN,message:"This room has no deferred cost admission. Use the squad CLI (recommended), or cancel without dispatch.".into(),retryable:false});
            }
            Ok(Admission::submitted(if args.no_wait {
                self.submit_commit_only(request).await
            } else {
                self.submit(request).await
            }))
        }
    }
    fn subscribe(&self) -> broadcast::Receiver<FeedItem>;
    fn page_events(
        &self,
        before: Option<Cursor>,
        limit: usize,
    ) -> impl Future<Output = Result<Vec<CommittedEnvelope>, RoomError>>;
    fn state(&self) -> impl Future<Output = Self::State>;
    fn export(
        &self,
        scope: ExportScope,
        id: Option<ContestId>,
    ) -> impl Future<Output = Result<String, RoomError>>;
    fn saved_room_document(&self) -> impl Future<Output = Result<String, RoomError>> {
        self.export(ExportScope::Room, None)
    }
    fn shutdown(&self) -> impl Future<Output = Result<(), RoomError>>;
    fn parse_context(state: &Self::State) -> ParseContext;
    fn progress(state: &Self::State, request: EventId) -> Progress;
    /// Includes causally related work, contest, accounting and supersession events.
    fn relevant(state: &Self::State, request: EventId, event: &CommittedEnvelope) -> bool;
}

#[derive(Debug, Clone, PartialEq)]
pub struct OpenPolicy {
    pub mode: OpenMode,
    pub commit_only: bool,
}
impl OpenPolicy {
    pub fn interactive() -> Self {
        Self {
            mode: OpenMode::Interactive,
            commit_only: false,
        }
    }
    pub fn send(no_wait: bool) -> Self {
        Self {
            mode: OpenMode::OneShot,
            commit_only: no_wait,
        }
    }
}
