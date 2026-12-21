//! The user's yes before something that cannot be undone, over MRTR (SEP-2322).
//!
//! The client retries the call with the answer in `inputResponses` and echoes `requestState`. An
//! accept counts only with a `requestState` this process sealed for the same question, within
//! [`TTL`], and only once: the accepted states stay in memory until they expire, so the question
//! itself is stateless but a repeated POST asks again. Without that binding, an `inputResponses` the client wrote on its own,
//! or one carried over to another call, would delete without the user having seen the question.
//!
//! The question names what goes (the note or the folder), so sealing it binds the answer to the
//! call. No principal goes in: the server has no authentication of its own, the gateway in front
//! does. A restart draws a new key, so a pending question is asked again.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use rmcp::model::{ElicitResult, ElicitationAction, RequestStateCodec, RequestStateError, SealOptions};
use serde_json::Value;

/// How long the user has to answer.
pub const TTL: Duration = Duration::from_secs(600);

/// Payload of the sealed state; what matters is in the associated data.
const PAYLOAD: &[u8] = b"confirm";

static CODEC: LazyLock<RequestStateCodec> = LazyLock::new(|| {
    let mut key = [0u8; RequestStateCodec::MIN_KEY_LENGTH];
    getrandom::fill(&mut key).expect("the OS has a random source");
    RequestStateCodec::try_new(key.to_vec()).expect("the key has the minimum length")
});

/// The states already accepted, until they expire: an accept runs the call once.
static USED: LazyLock<Mutex<HashMap<String, Instant>>> = LazyLock::new(Default::default);

/// Marks the state as used; false if it already was.
fn first_use(state: &str) -> bool {
    let mut used = USED.lock().unwrap_or_else(|e| e.into_inner());
    used.retain(|_, at| at.elapsed() < TTL);
    used.insert(state.to_string(), Instant::now()).is_none()
}

/// What to do with a call that needs confirmation.
#[derive(Debug, PartialEq)]
pub enum Verdict {
    /// Ask (again), with this `requestState`.
    Ask(String),
    /// The user accepted: run the call.
    Go,
    /// The user declined or cancelled: change nothing.
    Refused,
    /// The client sent something that is not an answer: a protocol error.
    Invalid(String),
}

/// Decides from the client's `answer` (its `inputResponses` entry) and the echoed `state`.
///
/// No answer, no state, a state for another question, an expired or forged one: ask again,
/// which is safe in every case, and a question the user has seen does not go through without
/// them. A state or an answer that cannot be parsed at all is a protocol error.
pub fn decide(question: &str, answer: Option<&Value>, state: Option<&str>) -> Verdict {
    decide_with(&CODEC, question, answer, state)
}

fn decide_with(codec: &RequestStateCodec, question: &str, answer: Option<&Value>, state: Option<&str>) -> Verdict {
    let ask = || Verdict::Ask(codec.seal_with(PAYLOAD, &SealOptions::new().associated_data(question.as_bytes()).ttl(TTL)));
    let (Some(answer), Some(state)) = (answer, state) else { return ask() };
    match codec.open_with(state, question.as_bytes()) {
        Ok(_) => {}
        Err(RequestStateError::IntegrityCheckFailed | RequestStateError::Expired | RequestStateError::UnknownKeyId) => return ask(),
        Err(err) => return Verdict::Invalid(format!("requestState: {err}")),
    }
    match serde_json::from_value::<ElicitResult>(answer.clone()) {
        Ok(r) if r.action == ElicitationAction::Accept => {
            if first_use(state) {
                Verdict::Go
            } else {
                ask()
            }
        }
        Ok(_) => Verdict::Refused,
        Err(err) => Verdict::Invalid(format!("inputResponses: not an elicitation result: {err}")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const Q: &str = "Apagar a nota a.md do Muninn. Não dá para desfazer. Confirma?";

    fn codec() -> RequestStateCodec {
        RequestStateCodec::try_new(vec![7u8; 32]).unwrap()
    }

    fn sealed(c: &RequestStateCodec, q: &str) -> String {
        let Verdict::Ask(s) = decide_with(c, q, None, None) else { panic!("no question") };
        s
    }

    #[test]
    fn only_an_answer_to_the_question_asked_counts() {
        let c = codec();
        let accept = json!({"action": "accept"});
        let state = sealed(&c, Q);
        assert_eq!(decide_with(&c, Q, Some(&accept), Some(&state)), Verdict::Go);
        assert!(matches!(decide_with(&c, Q, Some(&accept), Some(&state)), Verdict::Ask(_)), "the same accept does not count twice");
        assert_eq!(decide_with(&c, Q, Some(&json!({"action": "decline"})), Some(&state)), Verdict::Refused);
        assert_eq!(decide_with(&c, Q, Some(&json!({"action": "cancel"})), Some(&state)), Verdict::Refused);
        // An accept the client wrote without being asked, or carried to another note: ask.
        assert!(matches!(decide_with(&c, Q, Some(&accept), None), Verdict::Ask(_)));
        let other = sealed(&c, "Apagar a nota b.md do Muninn. Não dá para desfazer. Confirma?");
        assert!(matches!(decide_with(&c, Q, Some(&accept), Some(&other)), Verdict::Ask(_)));
        // Sealed by another process (a restart): ask.
        let foreign = sealed(&RequestStateCodec::try_new(vec![9u8; 32]).unwrap(), Q);
        assert!(matches!(decide_with(&c, Q, Some(&accept), Some(&foreign)), Verdict::Ask(_)));
        // A state but no answer: ask.
        assert!(matches!(decide_with(&c, Q, None, Some(&state)), Verdict::Ask(_)));
    }

    #[test]
    fn an_expired_state_asks_again() {
        let c = codec();
        let state = c.seal_with(PAYLOAD, &SealOptions::new().associated_data(Q.as_bytes()).ttl(Duration::from_millis(1)));
        std::thread::sleep(Duration::from_millis(5));
        assert!(matches!(decide_with(&c, Q, Some(&json!({"action": "accept"})), Some(&state)), Verdict::Ask(_)));
    }

    #[test]
    fn garbage_is_a_protocol_error() {
        let c = codec();
        let state = sealed(&c, Q);
        assert!(matches!(decide_with(&c, Q, Some(&json!({"action": "accept"})), Some("nonsense")), Verdict::Invalid(_)));
        assert!(matches!(decide_with(&c, Q, Some(&json!({"action": "maybe"})), Some(&state)), Verdict::Invalid(_)));
        assert!(matches!(decide_with(&c, Q, Some(&json!("yes")), Some(&state)), Verdict::Invalid(_)));
    }
}
