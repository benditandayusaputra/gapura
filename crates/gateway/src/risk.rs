//! Trust algorithm: R = 0.30 I + 0.25 P + 0.25 B + 0.20 A (each signal 0-100).
//! Rules follow SPEC_TEKNIS.md section 7; calibration changes are logged in STATUS.md.

use std::collections::{HashSet, VecDeque};
use std::net::IpAddr;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const WEIGHTS: [f64; 4] = [0.30, 0.25, 0.25, 0.20];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Posture {
    ManagedCompliant,
    ManagedNoncompliant,
    Unmanaged,
}

impl Posture {
    fn score(self) -> f64 {
        match self {
            Posture::ManagedCompliant => 0.0,
            Posture::ManagedNoncompliant => 60.0,
            Posture::Unmanaged => 80.0,
        }
    }
}

#[derive(Default)]
struct UserState {
    keys: HashSet<String>,
    new_key_at: Option<Instant>,
    mismatch_at: Vec<Instant>,
    /// Decaying behaviour contributions (time, points, reason).
    contrib: Vec<(Instant, f64, &'static str)>,
    seen_types: HashSet<String>,
    req_times: VecDeque<Instant>,
}

#[derive(Default)]
pub struct RiskEngine {
    users: DashMap<String, UserState>,
    posture: DashMap<String, Posture>,
    ioc: RwLock<HashSet<IpAddr>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Score {
    pub r: i64,
    pub identity: i64,
    pub device: i64,
    pub behavior: i64,
    pub threat: i64,
}

impl Score {
    pub fn band(&self) -> &'static str {
        match self.r {
            r if r >= 80 => "deny",
            r if r >= 60 => "read_only",
            r if r >= 40 => "step_up",
            _ => "allow",
        }
    }
    pub fn to_json(&self) -> Value {
        json!({"r": self.r, "identity": self.identity, "device": self.device, "behavior": self.behavior,
            "threat": self.threat, "weights": WEIGHTS, "band": self.band()})
    }
}

const TEN_MIN: Duration = Duration::from_secs(600);

impl RiskEngine {
    pub fn reset(&self) {
        self.users.clear();
        self.posture.clear();
    }

    pub fn set_posture(&self, user: &str, p: Posture) {
        self.posture.insert(user.to_string(), p);
    }

    pub fn set_ioc(&self, ips: impl IntoIterator<Item = IpAddr>) {
        *self.ioc.write().unwrap() = ips.into_iter().collect();
    }

    pub fn ioc_list(&self) -> Vec<String> {
        let mut v: Vec<String> = self.ioc.read().unwrap().iter().map(|i| i.to_string()).collect();
        v.sort();
        v
    }

    pub fn postures(&self) -> Value {
        json!(self.posture.iter().map(|e| (e.key().clone(), json!(e.value()))).collect::<serde_json::Map<_, _>>())
    }

    /// The bound key of a valid request; a key change for a known user raises S_identitas.
    pub fn note_key(&self, user: &str, jkt: &str) {
        let mut u = self.users.entry(user.to_string()).or_default();
        if !u.keys.contains(jkt) {
            if !u.keys.is_empty() {
                u.new_key_at = Some(Instant::now());
            }
            u.keys.insert(jkt.to_string());
        }
    }

    /// The victim's token was presented with a foreign DPoP key.
    pub fn note_mismatch(&self, user: &str) {
        self.users.entry(user.to_string()).or_default().mismatch_at.push(Instant::now());
    }

    pub fn note_bola_denial(&self, user: &str) {
        self.users.entry(user.to_string()).or_default().contrib.push((Instant::now(), 15.0, "bola"));
    }

    /// Record the request (rate, first-time resource type) and compute R.
    pub fn score(&self, user: &str, is_customer: bool, ip: Option<IpAddr>, rtype: &str) -> Score {
        let now = Instant::now();
        let mut u = self.users.entry(user.to_string()).or_default();
        u.req_times.push_back(now);
        while u.req_times.front().is_some_and(|t| now.duration_since(*t) > Duration::from_secs(60)) {
            u.req_times.pop_front();
        }
        if u.seen_types.insert(rtype.to_string()) {
            u.contrib.push((now, 20.0, "new_type"));
        }
        u.mismatch_at.retain(|t| now.duration_since(*t) < TEN_MIN);
        u.contrib.retain(|(t, p, _)| p - 10.0 * now.duration_since(*t).as_secs_f64() / 60.0 > 0.0);

        // S_identitas: passkey-only realm => AAL2 base 10.
        let mut identity = 10.0;
        if u.new_key_at.is_some_and(|t| now.duration_since(t) < TEN_MIN) {
            identity += 30.0;
        }
        identity += 40.0 * u.mismatch_at.len() as f64;
        let identity = identity.min(100.0);

        let device = if is_customer {
            20.0
        } else {
            self.posture.get(user).map(|p| p.score()).unwrap_or(0.0)
        };

        let decayed: f64 = u
            .contrib
            .iter()
            .map(|(t, p, _)| (p - 10.0 * now.duration_since(*t).as_secs_f64() / 60.0).max(0.0))
            .sum();
        let rate = if u.req_times.len() > 100 { 40.0 } else { 0.0 };
        let behavior = (decayed + rate).min(100.0);

        let threat = if ip.is_some_and(|ip| self.ioc.read().unwrap().contains(&ip)) { 90.0 } else { 0.0 };

        let r = WEIGHTS[0] * identity + WEIGHTS[1] * device + WEIGHTS[2] * behavior + WEIGHTS[3] * threat;
        Score {
            r: r.round() as i64,
            identity: identity.round() as i64,
            device: device.round() as i64,
            behavior: behavior.round() as i64,
            threat: threat.round() as i64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_customer_is_low() {
        let e = RiskEngine::default();
        let s = e.score("sari", true, None, "order:read");
        assert_eq!((s.identity, s.device, s.behavior, s.threat), (10, 20, 20, 0));
        assert_eq!(s.r, 13);
        assert_eq!(s.band(), "allow");
    }

    #[test]
    fn escalation_like_s6() {
        let e = RiskEngine::default();
        let ip: IpAddr = "172.30.1.66".parse().unwrap();
        e.note_key("tono", "k1");
        assert_eq!(e.score("tono", false, Some(ip), "customer:export").band(), "allow");
        e.set_posture("tono", Posture::Unmanaged);
        e.set_ioc([ip]);
        assert_eq!(e.score("tono", false, Some(ip), "customer:export").band(), "step_up");
        e.note_key("tono", "k3");
        for _ in 0..101 {
            e.score("tono", false, Some(ip), "customer:read");
        }
        assert_eq!(e.score("tono", false, Some(ip), "customer:export").band(), "read_only");
        e.note_mismatch("tono");
        e.note_mismatch("tono");
        assert_eq!(e.score("tono", false, Some(ip), "customer:read").band(), "deny");
    }
}
