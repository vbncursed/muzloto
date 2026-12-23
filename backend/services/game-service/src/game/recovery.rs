use super::room::Member;
use game_api::v1::LeaveDraft;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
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

#[derive(Default)]
pub(super) struct Recovery {
    drafts: HashMap<String, (String, LeaveDraft)>,
    exits: HashMap<String, Exit>,
}
struct Exit {
    name: String,
    digest: [u8; 32],
}

impl Recovery {
    pub fn prepare(&mut self, browser: &str, id: &str) -> Result<LeaveDraft, Status> {
        if let Some((previous, draft)) = self.drafts.get(browser)
            && previous == id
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
        };
        self.drafts
            .insert(browser.into(), (id.into(), draft.clone()));
        Ok(draft)
    }
    pub fn confirm(&mut self, member: &Member, id: &str) -> Result<(), Status> {
        let (_, draft) = self
            .drafts
            .get(&member.browser)
            .filter(|(_, d)| d.leave_id == id)
            .ok_or_else(|| Status::failed_precondition("STALE_LEAVE"))?;
        self.exits.insert(
            member.browser.clone(),
            Exit {
                name: member.player.name.clone(),
                digest: digest(&draft.recovery_code),
            },
        );
        self.drafts.remove(&member.browser);
        Ok(())
    }
    pub fn discard(&mut self, browser: &str) {
        self.drafts.remove(browser);
        self.exits.remove(browser);
    }
}
