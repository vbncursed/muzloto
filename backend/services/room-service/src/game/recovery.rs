use super::room::Member;
use game_api::v1::{
    Access, Decision, LeaveDraft, PendingReturn, Player, RequestReturnRequest, ReturnState,
    ReturnStatus,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::collections::VecDeque;
use std::time::{SystemTime, UNIX_EPOCH};
use tonic::Status;

fn digest(code: &str) -> [u8; 32] {
    Sha256::digest(code.trim().replace('-', "").to_ascii_uppercase().as_bytes()).into()
}

fn generate() -> Result<String, Status> {
    const SYMBOLS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let mut bytes = [0; 8];
    getrandom::fill(&mut bytes).map_err(|_| Status::internal("Random source unavailable"))?;
    let mut value: String = bytes
        .into_iter()
        .map(|b| SYMBOLS[(b & 31) as usize] as char)
        .collect();
    value.insert(4, '-');
    Ok(value)
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub(super) struct Recovery {
    drafts: HashMap<String, (String, LeaveDraft)>,
    exits: HashMap<String, Exit>,
    attempts: VecDeque<(SystemTime, String)>,
}
#[derive(Clone, Serialize, Deserialize)]
struct Exit {
    player_id: String,
    name: String,
    application: Option<Application>,
    digest: [u8; 32],
}

impl Recovery {
    pub fn prepare(
        &mut self,
        browser: &str,
        id: &str,
        successor: Option<Player>,
    ) -> Result<LeaveDraft, Status> {
        if let Some((previous, draft)) = self.drafts.get(browser)
            && previous == id
            && draft.successor == successor
        {
            return Ok(draft.clone());
        }
        let code = generate()?;
        if self.exits.values().any(|e| e.digest == digest(&code))
            || self.drafts.values().any(|(_, d)| d.recovery_code == code)
        {
            return Err(Status::unavailable("Retry preparation"));
        }
        let draft = LeaveDraft {
            leave_id: super::random_id()?,
            recovery_code: code,
            successor,
            ended: false,
        };
        self.drafts
            .insert(browser.into(), (id.into(), draft.clone()));
        Ok(draft)
    }
    pub fn confirm(
        &mut self,
        member: &Member,
        id: &str,
        successor: Option<&Player>,
    ) -> Result<(), Status> {
        let (_, draft) = self
            .drafts
            .get(&member.browser)
            .filter(|(_, d)| d.leave_id == id && d.successor.as_ref() == successor)
            .ok_or_else(|| Status::failed_precondition("STALE_LEAVE"))?;
        self.exits.insert(
            member.browser.clone(),
            Exit {
                player_id: member.player.id.clone(),
                name: member.player.name.clone(),
                application: None,
                digest: digest(&draft.recovery_code),
            },
        );
        self.drafts.remove(&member.browser);
        Ok(())
    }
    pub fn discard(&mut self, browser: &str) {
        self.drafts.remove(browser);
        self.exits.retain(|source, exit| {
            source != browser
                && !exit
                    .application
                    .as_ref()
                    .is_some_and(|a| a.browser == browser && a.state == ReturnState::Approved)
        });
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Application {
    player_id: String,
    pub public: PendingReturn,
    browser: String,
    request_id: String,
    secret: String,
    state: ReturnState,
}

impl Application {
    pub fn status(&self, name_taken: bool) -> ReturnStatus {
        ReturnStatus {
            id: self.public.id.clone(),
            state: self.state as i32,
            name_taken,
        }
    }
}

fn denied() -> Status {
    Status::permission_denied("RETURN_DENIED")
}

impl Recovery {
    fn limit(&mut self, browser: &str) -> Result<(), Status> {
        while self
            .attempts
            .front()
            .is_some_and(|(at, _)| at.elapsed().unwrap_or_default().as_secs() >= 60)
        {
            self.attempts.pop_front();
        }
        if self.attempts.len() >= 60
            || self.attempts.iter().filter(|(_, b)| b == browser).count() >= 6
        {
            return Err(Status::resource_exhausted("TOO_MANY_ATTEMPTS"));
        }
        self.attempts.push_back((SystemTime::now(), browser.into()));
        Ok(())
    }

    pub fn request(
        &mut self,
        input: &RequestReturnRequest,
        browser: &str,
        secret: &str,
        access: Access,
        taken: bool,
        admitted: impl Fn(&str) -> bool,
    ) -> Result<ReturnStatus, Status> {
        let normalized = input.name.trim().to_lowercase();
        let hash = digest(&input.recovery_code);
        let matches = |source: &str, exit: &Exit| {
            admitted(&exit.player_id)
                && exit.name.to_lowercase() == normalized
                && if input.recovery_code.is_empty() {
                    source == browser
                } else {
                    exit.digest == hash
                }
        };
        if let Some((source, exit, application)) = self.replay(secret) {
            if (
                application.request_id.as_str(),
                application.browser.as_str(),
            ) == (input.request_id.as_str(), browser)
                && matches(source, exit)
            {
                return Ok(application.status(taken));
            }
            return Err(denied());
        }
        self.limit(browser)?;
        let (_, exit) = self
            .exits
            .iter_mut()
            .find(|(source, e)| matches(source, e))
            .ok_or_else(denied)?;
        exit.apply(input, browser, secret, access, taken)
    }

    fn replay(&self, secret: &str) -> Option<(&str, &Exit, &Application)> {
        self.exits.iter().find_map(|(source, exit)| {
            let application = exit.application.as_ref()?;
            (application.secret == secret).then_some((source.as_str(), exit, application))
        })
    }

    pub fn pending(&self) -> Vec<PendingReturn> {
        let mut requests: Vec<_> = self
            .exits
            .values()
            .filter_map(|exit| exit.application.as_ref())
            .filter(|a| a.state == ReturnState::Pending)
            .map(|a| a.public.clone())
            .collect();
        requests.sort_by_key(|r| r.created_at);
        requests
    }

    pub fn reset_requests(&mut self) {
        for exit in self.exits.values_mut() {
            exit.application = None;
        }
    }

    pub fn lookup(&self, id: &str, browser: &str, secret: &str) -> Result<&Application, Status> {
        self.exits
            .values()
            .filter_map(|e| e.application.as_ref())
            .find(|a| a.public.id == id && a.browser == browser && a.secret == secret)
            .ok_or_else(|| Status::not_found("RETURN_EXPIRED"))
    }

    pub fn decide(&mut self, id: &str, decision: Decision) -> Result<(), Status> {
        let state = match decision {
            Decision::Approve => ReturnState::Approved,
            Decision::Decline => ReturnState::Declined,
            _ => return Err(Status::invalid_argument("Invalid decision")),
        };
        let a = self
            .exits
            .values_mut()
            .filter_map(|e| e.application.as_mut())
            .find(|a| a.public.id == id)
            .ok_or_else(|| Status::not_found("RETURN_EXPIRED"))?;
        if a.state != ReturnState::Pending && a.state != state {
            return Err(Status::already_exists("RETURN_DECIDED"));
        }
        a.state = state;
        Ok(())
    }

    pub fn authorize(&self, id: &str, member: &Member, secret: &str) -> Result<String, Status> {
        let a = self.lookup(id, &member.browser, secret)?;
        if a.state != ReturnState::Approved || secret == member.token {
            return Err(denied());
        }
        Ok(a.player_id.clone())
    }
}

impl Exit {
    fn apply(
        &mut self,
        input: &RequestReturnRequest,
        browser: &str,
        secret: &str,
        access: Access,
        taken: bool,
    ) -> Result<ReturnStatus, Status> {
        if self
            .application
            .as_ref()
            .is_some_and(|a| a.state != ReturnState::Declined)
        {
            return Err(Status::already_exists("RETURN_EXISTS"));
        }
        let application = Application {
            player_id: self.player_id.clone(),
            public: PendingReturn {
                id: super::random_id()?,
                name: self.name.clone(),
                created_at: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis() as i64,
            },
            browser: browser.into(),
            secret: secret.into(),
            request_id: input.request_id.clone(),
            state: if access == Access::Closed {
                ReturnState::Pending
            } else {
                ReturnState::Approved
            },
        };
        let status = application.status(taken);
        self.application = Some(application);
        Ok(status)
    }
}
