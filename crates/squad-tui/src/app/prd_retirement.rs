//! Completed PRD stages cannot retain their old admission or refusal UI.
use super::*;
use crate::session::PrdStageRetirement;
impl App {
    fn prd_request_owner(&self, request: &Request) -> Option<Option<ContestId>> {
        match request {
            Request::HumanAnswer { contest_id, .. }
                if self
                    .session
                    .contests
                    .get(contest_id)
                    .and_then(|view| view.state.as_ref())
                    .is_some_and(|state| matches!(state, ContestState::BassAckwardsPrd(_))) =>
            {
                Some(Some(*contest_id))
            }
            Request::UserMessage {
                parsed:
                    ParsedInput::Slash {
                        action: parser::SlashAction::Continue { .. },
                        ..
                    },
                ..
            }
            | Request::FreshMessage {
                parsed:
                    ParsedInput::Slash {
                        action: parser::SlashAction::Continue { .. },
                        ..
                    },
                ..
            } if self
                .session
                .snapshot
                .context
                .pending_human
                .as_ref()
                .is_some_and(|pending| pending.kind == ContestKind::BassAckwardsPrd) =>
            {
                Some(
                    self.session
                        .snapshot
                        .context
                        .pending_human
                        .as_ref()
                        .map(|pending| pending.contest_id),
                )
            }
            Request::FollowupStart { source, .. }
            | Request::FollowupApprove { source, .. }
            | Request::FollowupQuote { source, .. }
                if source.mode == FollowupMode::Prd =>
            {
                Some(None)
            }
            Request::UserMessage {
                parsed: ParsedInput::BassAckwardsPrd { .. },
                ..
            }
            | Request::FreshMessage {
                parsed: ParsedInput::BassAckwardsPrd { .. },
                ..
            } => Some(None),
            Request::ContestConfirm { contest_id, .. }
            | Request::ContestCancel { contest_id, .. }
            | Request::ContestExpire { contest_id, .. }
                if self
                    .session
                    .contests
                    .get(contest_id)
                    .and_then(|view| view.state.as_ref())
                    .is_some_and(|state| matches!(state, ContestState::BassAckwardsPrd(_))) =>
            {
                Some(Some(*contest_id))
            }
            _ => None,
        }
    }
    pub(super) fn track_prd_admission(&mut self, request: &Request) {
        let id = squad_core::router::request_id(request);
        if let Some(owner) = self.prd_request_owner(request) {
            if self.prd_admission_request.map(|(request, _)| request) != Some(id) {
                self.prd_review_cursor = self
                    .session
                    .snapshot
                    .events
                    .iter()
                    .map(|event| event.commit.seq)
                    .max();
            }
            self.prd_admission_source = match request {
                Request::FollowupStart { source, .. }
                | Request::FollowupApprove { source, .. }
                | Request::FollowupQuote { source, .. } => Some(source.clone()),
                _ => None,
            };
            self.prd_admission_request = Some((id, owner));
        } else {
            self.prd_admission_request = None;
            self.prd_admission_source = None;
        }
    }
    fn retired_prd_request(&self, request: &Request, scope: &PrdStageRetirement) -> bool {
        scope
            .requests
            .contains(&squad_core::router::request_id(request))
            || self
                .prd_request_owner(request)
                .flatten()
                .is_some_and(|owner| scope.contests.contains(&owner))
            || (self.prd_admission_request.map(|(id, _)| id)
                == Some(squad_core::router::request_id(request))
                && self.prd_admission_source.as_ref().is_some_and(|source| {
                    self.session.prd_source_retired(source, scope)
                        && !self.session.prd_review_after_completion(
                            source,
                            self.prd_review_cursor,
                            scope,
                        )
                }))
    }
    pub(crate) fn retire_prd_stage_admissions(&mut self) {
        self.session.retire_prd_preflights();
        let scope = self.session.prd_stage_retirement();
        if scope.contests.is_empty() {
            return;
        }
        if let Some(request) = self.pending.clone() {
            self.track_prd_admission(&request);
        }
        let retired_error = self.session.prd_error_retired(&scope);
        if retired_error {
            self.session.dismiss_error();
        }
        let retired_tracked = self.prd_admission_request.is_some_and(|(id, owner)| {
            scope.requests.contains(&id)
                || owner.is_some_and(|owner| scope.contests.contains(&owner))
                || self.prd_admission_source.as_ref().is_some_and(|source| {
                    self.session.prd_source_retired(source, &scope)
                        && !self.session.prd_review_after_completion(
                            source,
                            self.prd_review_cursor,
                            &scope,
                        )
                })
        });
        let retired_pending = self
            .pending
            .as_ref()
            .is_some_and(|request| self.retired_prd_request(request, &scope))
            || self
                .now_what
                .pending_request
                .as_ref()
                .is_some_and(|request| self.retired_prd_request(request, &scope));
        if self
            .pending
            .as_ref()
            .is_some_and(|request| self.retired_prd_request(request, &scope))
            && let Some(request) = self.pending.take()
        {
            self.retired_prd_requests
                .insert(squad_core::router::request_id(&request));
        }
        if self
            .now_what
            .pending_request
            .as_ref()
            .is_some_and(|request| self.retired_prd_request(request, &scope))
        {
            self.now_what.pending_request = None;
        }
        if retired_tracked {
            self.prd_review_cursor = None;
            self.prd_admission_source = None;
            if let Some((id, _)) = self.prd_admission_request.take() {
                self.retired_prd_requests.insert(id);
            }
            self.awaiting_ack = false;
            self.pending_updates.clear();
            self.working = None;
            self.preflight_cancel_pending = false;
            self.preflight_restore_pending = false;
        }
        let source = self.now_what.prd_recovery.source.as_ref();
        let newer_request = self.prd_admission_request.is_some_and(|(id, owner)| {
            !scope.requests.contains(&id)
                && !owner.is_some_and(|owner| scope.contests.contains(&owner))
        }) || self
            .now_what
            .pending_request
            .as_ref()
            .is_some_and(|request| {
                self.prd_request_owner(request).is_some()
                    && !self.retired_prd_request(request, &scope)
            });
        let newer_review = source.is_some_and(|source| {
            self.session
                .prd_review_after_completion(source, self.prd_review_cursor, &scope)
        });
        if !newer_request
            && !newer_review
            && (retired_error
                || retired_tracked
                || retired_pending
                || source.is_some_and(|source| self.session.prd_source_retired(source, &scope)))
        {
            self.now_what.prd_recovery = Default::default();
            self.now_what
                .unavailable_actions
                .remove(&crate::now_what::Action::Prd);
            self.now_what
                .unavailable_actions
                .remove(&crate::now_what::Action::Rematch);
            if matches!(
                self.now_what.blocked_action,
                Some(crate::now_what::Action::Prd | crate::now_what::Action::Rematch)
            ) {
                self.now_what.blocked_action = None;
            }
            if matches!(
                self.now_what.confirmation,
                Some(crate::now_what::Action::Prd | crate::now_what::Action::Rematch)
            ) {
                self.now_what.confirmation = None;
                self.now_what.quote_pending = false;
                self.now_what.quoted_stage = None;
                self.now_what.menu = None;
            }
            self.recovery_review = false;
            self.recovery_menu_view = None;
            self.recovery_scroll = 0;
            self.prd_review_cursor = None;
            self.dirty = true;
        }
    }
    pub(super) fn retired_prd_result(&mut self, result: &RequestResult) -> bool {
        self.retire_prd_stage_admissions();
        let (id, owner) = match result {
            RequestResult::Rejected { request_id, error } => (*request_id, error.contest_id),
            RequestResult::Accepted { request_id, .. }
            | RequestResult::PendingConfirmation { request_id, .. } => (*request_id, None),
            _ => return false,
        };
        let scope = self.session.prd_stage_retirement();
        self.retired_prd_requests.contains(&id)
            || scope.requests.contains(&id)
            || (self.prd_admission_request.map(|(request, _)| request) != Some(id)
                && owner.is_some_and(|owner| scope.contests.contains(&owner)))
    }
}
