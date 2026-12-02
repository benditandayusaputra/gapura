//! Cedar policy evaluation (in-process PDP).

use std::collections::HashSet;
use std::path::Path;
use std::str::FromStr;

use anyhow::{Context as _, Result, bail};
use cedar_policy::{
    ActionConstraint, Authorizer, Context, Decision, Entities, EntityUid, PolicySet, Request, Schema, ValidationMode,
    Validator,
};
use serde_json::{Value, json};

pub struct Pdp {
    schema: Schema,
    policies: PolicySet,
    authorizer: Authorizer,
}

/// Outcome classified into the four GAPURA decisions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Allow,
    StepUp,
    ReadOnly,
    Deny,
}

impl Outcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Outcome::Allow => "allow",
            Outcome::StepUp => "step_up",
            Outcome::ReadOnly => "read_only",
            Outcome::Deny => "deny",
        }
    }
}

pub struct Verdict {
    pub outcome: Outcome,
    /// Determining policies; for an unmatched permit: "<id> (tidak cocok)".
    pub policies: Vec<String>,
}

pub struct Ask<'a> {
    pub principal_type: &'a str,
    pub principal_id: &'a str,
    pub principal_attrs: Value,
    pub roles: &'a [String],
    pub action: &'a str,
    pub resource_type: &'a str,
    pub resource_id: &'a str,
    pub resource_attrs: Value,
    pub context: Value,
}

impl Pdp {
    pub fn load(dir: &Path) -> Result<Self> {
        let schema_src = std::fs::read_to_string(dir.join("gapura.cedarschema"))?;
        let (schema, warnings) = Schema::from_cedarschema_str(&schema_src).context("parse schema")?;
        for w in warnings {
            tracing::warn!("schema: {w}");
        }
        let policies = PolicySet::from_str(&std::fs::read_to_string(dir.join("gapura.cedar"))?)
            .map_err(|e| anyhow::anyhow!("parse policies: {e}"))?;
        let res = Validator::new(schema.clone()).validate(&policies, ValidationMode::Strict);
        if !res.validation_passed() {
            let errs: Vec<String> = res.validation_errors().map(|e| e.to_string()).collect();
            bail!("policy validation (strict) failed: {}", errs.join("; "));
        }
        Ok(Self { schema, policies, authorizer: Authorizer::new() })
    }

    pub fn policy_count(&self) -> usize {
        self.policies.policies().count()
    }

    /// Permit policies whose action scope covers `action` (to explain "no permit matched").
    fn permits_for(&self, action: &EntityUid) -> Vec<String> {
        self.policies
            .policies()
            .filter(|p| p.effect() == cedar_policy::Effect::Permit)
            .filter(|p| match p.action_constraint() {
                ActionConstraint::Any => true,
                ActionConstraint::Eq(a) => &a == action,
                ActionConstraint::In(v) => v.iter().any(|a| a == action),
            })
            .map(|p| p.annotation("id").unwrap_or("?").to_string())
            .collect()
    }

    pub fn decide(&self, ask: &Ask) -> Verdict {
        match self.try_decide(ask) {
            Ok(v) => v,
            Err(e) => Verdict { outcome: Outcome::Deny, policies: vec![format!("skema: {e}")] },
        }
    }

    fn try_decide(&self, ask: &Ask) -> Result<Verdict> {
        let ptype = format!("Gapura::{}", ask.principal_type);
        let rtype = format!("Gapura::{}", ask.resource_type);
        let mut entities = vec![json!({
            "uid": {"type": ptype, "id": ask.principal_id},
            "attrs": ask.principal_attrs,
            "parents": ask.roles.iter().map(|r| json!({"type":"Gapura::Role","id": r})).collect::<Vec<_>>(),
        })];
        for r in ask.roles {
            entities.push(json!({"uid": {"type":"Gapura::Role","id": r}, "attrs": {}, "parents": []}));
        }
        entities.push(json!({"uid": {"type": rtype, "id": ask.resource_id}, "attrs": ask.resource_attrs, "parents": []}));
        let entities = Entities::from_json_value(Value::Array(entities), Some(&self.schema))?;

        let p = EntityUid::from_str(&format!("{ptype}::{}", json!(ask.principal_id)))?;
        let a = EntityUid::from_str(&format!("Gapura::Action::{}", json!(ask.action)))?;
        let r = EntityUid::from_str(&format!("{rtype}::{}", json!(ask.resource_id)))?;
        let ctx = Context::from_json_value(ask.context.clone(), Some((&self.schema, &a)))?;
        let req = Request::new(p, a.clone(), r, ctx, Some(&self.schema))?;
        let resp = self.authorizer.is_authorized(&req, &self.policies, &entities);
        let mut ids: Vec<String> = resp
            .diagnostics()
            .reason()
            .map(|pid| self.policies.policy(pid).and_then(|p| p.annotation("id")).unwrap_or(pid.as_ref()).to_string())
            .collect();
        ids.sort();
        for e in resp.diagnostics().errors() {
            tracing::warn!("cedar evaluation error: {e}");
        }
        let outcome = match resp.decision() {
            Decision::Allow => Outcome::Allow,
            Decision::Deny => {
                let set: HashSet<&str> = ids.iter().map(String::as_str).collect();
                if set.contains("deny-high-risk") {
                    Outcome::Deny
                } else if set.contains("read-only-band") {
                    Outcome::ReadOnly
                } else if set.len() == 1 && set.contains("step-up-band") {
                    Outcome::StepUp
                } else {
                    if ids.is_empty() {
                        ids = self.permits_for(&a).into_iter().map(|id| format!("{id} (tidak cocok)")).collect();
                        if ids.is_empty() {
                            ids.push("tidak ada permit untuk aksi ini".into());
                        }
                    }
                    Outcome::Deny
                }
            }
        };
        Ok(Verdict { outcome, policies: ids })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pdp() -> Pdp {
        Pdp::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../policies")).expect("policies valid (strict)")
    }

    fn ctx(risk: i64, step_up: bool, managed: bool, approval: Option<&str>) -> Value {
        let mut c = json!({"risk_score": risk, "dpop_bound": true, "step_up_fresh": step_up,
            "device": {"managed": managed}, "authn": {"aal": 2}});
        if let Some(a) = approval {
            c["approval"] = json!({"approver": {"__entity": {"type": "Gapura::Employee", "id": a}}});
        }
        c
    }

    fn order(pdp: &Pdp, who: &str, owner: &str, action: &str, risk: i64) -> Verdict {
        pdp.decide(&Ask {
            principal_type: "Customer", principal_id: who, principal_attrs: json!({"region":"JKT"}),
            roles: &["customer".to_string()], action, resource_type: "Order", resource_id: "ORD-1",
            resource_attrs: json!({"owner": {"__entity": {"type":"Gapura::Customer","id": owner}}}),
            context: ctx(risk, false, true, None),
        })
    }

    fn employee(pdp: &Pdp, who: &str, role: &str, region: &str, action: &str, rtype: &str, rattrs: Value, c: Value) -> Verdict {
        pdp.decide(&Ask {
            principal_type: "Employee", principal_id: who, principal_attrs: json!({"region": region, "department":"X"}),
            roles: &[role.to_string()], action, resource_type: rtype, resource_id: "r1", resource_attrs: rattrs, context: c,
        })
    }

    #[test]
    fn strict_validation_passes() {
        assert!(pdp().policy_count() >= 11);
    }

    #[test]
    fn customer_own_orders() {
        let p = pdp();
        assert_eq!(order(&p, "sari", "sari", "order:read", 10).outcome, Outcome::Allow);
        let v = order(&p, "sari", "budi", "order:read", 10);
        assert_eq!(v.outcome, Outcome::Deny);
        assert_eq!(v.policies, vec!["customer-own-orders (tidak cocok)".to_string()]);
    }

    #[test]
    fn read_only_band_keeps_reads() {
        let p = pdp();
        assert_eq!(order(&p, "sari", "sari", "order:read", 65).outcome, Outcome::Allow);
        assert_eq!(order(&p, "sari", "sari", "order:create", 65).outcome, Outcome::ReadOnly);
    }

    #[test]
    fn deny_high_risk() {
        let p = pdp();
        let v = order(&p, "sari", "sari", "order:read", 80);
        assert_eq!(v.outcome, Outcome::Deny);
        assert_eq!(v.policies, vec!["deny-high-risk".to_string()]);
    }

    #[test]
    fn cs_agent_region_and_device() {
        let p = pdp();
        let yog = json!({"region":"YOG"});
        assert_eq!(employee(&p, "rina", "cs-agent", "YOG", "customer:read", "Customer", yog.clone(), ctx(5, false, true, None)).outcome, Outcome::Allow);
        assert_eq!(employee(&p, "rina", "cs-agent", "YOG", "customer:read", "Customer", json!({"region":"JKT"}), ctx(5, false, true, None)).outcome, Outcome::Deny);
        assert_eq!(employee(&p, "rina", "cs-agent", "YOG", "customer:read", "Customer", yog, ctx(5, false, false, None)).outcome, Outcome::Deny);
    }

    #[test]
    fn export_four_eyes_and_bands() {
        let p = pdp();
        let c = json!({"region":"ALL"});
        let exp = |risk, step, appr| employee(&p, "tono", "data-analyst", "JKT", "customer:export", "Customer", c.clone(), ctx(risk, step, true, appr)).outcome;
        assert_eq!(exp(5, false, Some("maya")), Outcome::Allow);
        assert_eq!(exp(5, false, None), Outcome::Deny);
        assert_eq!(exp(5, false, Some("tono")), Outcome::Deny, "self approval");
        assert_eq!(exp(45, false, Some("maya")), Outcome::StepUp);
        assert_eq!(exp(45, true, Some("maya")), Outcome::Allow);
        assert_eq!(exp(65, true, Some("maya")), Outcome::ReadOnly);
        assert_eq!(exp(85, true, Some("maya")), Outcome::Deny);
    }

    #[test]
    fn analyst_reads_in_read_only_band() {
        let p = pdp();
        assert_eq!(employee(&p, "tono", "data-analyst", "JKT", "customer:read", "Customer", json!({"region":"SBY"}), ctx(65, false, false, None)).outcome, Outcome::Allow);
    }

    #[test]
    fn approver_approves() {
        let p = pdp();
        assert_eq!(employee(&p, "maya", "approver", "JKT", "customer:approve-export", "Customer", json!({"region":"ALL"}), ctx(5, false, true, None)).outcome, Outcome::Allow);
        assert_eq!(employee(&p, "tono", "data-analyst", "JKT", "customer:approve-export", "Customer", json!({"region":"ALL"}), ctx(5, false, true, None)).outcome, Outcome::Deny);
    }

    #[test]
    fn approvals_list_for_participants_only() {
        let p = pdp();
        let r = json!({"region":"ALL"});
        let read = |u: &str, role: &str| employee(&p, u, role, "JKT", "approval:read", "Customer", r.clone(), ctx(5, false, true, None)).outcome;
        assert_eq!(read("maya", "approver"), Outcome::Allow);
        assert_eq!(read("tono", "data-analyst"), Outcome::Allow);
        assert_eq!(read("dimas", "hr-staff"), Outcome::Deny);
    }

    #[test]
    fn hr_reads_honeytoken() {
        let p = pdp();
        let ht = json!({"sensitivity":"tinggi","is_honeytoken": true});
        assert_eq!(employee(&p, "dimas", "hr-staff", "JKT", "document:read", "Document", ht.clone(), ctx(10, false, true, None)).outcome, Outcome::Allow);
        assert_eq!(employee(&p, "rina", "cs-agent", "YOG", "document:read", "Document", ht, ctx(10, false, true, None)).outcome, Outcome::Deny);
    }

    #[test]
    fn console_only_soc() {
        let p = pdp();
        assert_eq!(employee(&p, "anggit", "soc-analyst", "JKT", "console:read", "Console", json!({}), ctx(5, false, true, None)).outcome, Outcome::Allow);
        assert_eq!(employee(&p, "tono", "data-analyst", "JKT", "console:read", "Console", json!({}), ctx(5, false, true, None)).outcome, Outcome::Deny);
    }

    #[test]
    fn customer_cannot_use_employee_actions() {
        let p = pdp();
        let v = p.decide(&Ask { principal_type: "Customer", principal_id: "sari", principal_attrs: json!({"region":"JKT"}),
            roles: &["customer".to_string()], action: "customer:read", resource_type: "Customer", resource_id: "c1",
            resource_attrs: json!({"region":"JKT"}), context: ctx(5, false, true, None) });
        assert_eq!(v.outcome, Outcome::Deny);
    }

    /// Spike C: evaluation latency including entity/context construction (run with --ignored).
    #[test]
    #[ignore]
    fn bench_decide_latency() {
        let p = pdp();
        let mut us: Vec<f64> = (0..20_000)
            .map(|i| {
                let t = std::time::Instant::now();
                let owner = if i % 2 == 0 { "sari" } else { "budi" };
                std::hint::black_box(order(&p, "sari", owner, "order:read", (i % 90) as i64));
                t.elapsed().as_secs_f64() * 1e6
            })
            .collect();
        us.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = |f: f64| us[((us.len() as f64) * f) as usize];
        println!("cedar decide (20000x): p50={:.1}us p95={:.1}us p99={:.1}us max={:.1}us", q(0.5), q(0.95), q(0.99), us[us.len() - 1]);
    }
}
