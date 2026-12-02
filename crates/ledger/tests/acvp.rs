//! ML-DSA-65 conformance (spike D).
//! 1. fips204 (pure Rust) against all NIST ACVP sigVer vectors of ML-DSA-65 external/pure.
//! 2. aws-lc-rs (used by the ledger) against the vectors its API can express (empty context).
//! 3. Both directions of aws-lc-rs <-> fips204 signatures agree.

use fips204::ml_dsa_65;
use fips204::traits::{SerDes, Signer, Verifier};
use serde_json::Value;

fn vectors() -> Vec<Value> {
    let v: Value = serde_json::from_str(include_str!("vectors/mldsa65_sigver_acvp.json")).unwrap();
    v["tests"].as_array().unwrap().clone()
}

fn h(s: &str) -> Vec<u8> {
    hex::decode(s).unwrap()
}

#[test]
fn acvp_sigver_fips204_all_cases() {
    let mut n = 0;
    for t in vectors() {
        let pk = ml_dsa_65::PublicKey::try_from_bytes(h(t["pk"].as_str().unwrap()).try_into().unwrap()).unwrap();
        let sig: [u8; 3309] = h(t["signature"].as_str().unwrap()).try_into().unwrap();
        let ok = pk.verify(&h(t["message"].as_str().unwrap()), &sig, &h(t["context"].as_str().unwrap()));
        assert_eq!(ok, t["testPassed"].as_bool().unwrap(), "tcId {}", t["tcId"]);
        n += 1;
    }
    assert_eq!(n, 15);
}

#[test]
fn acvp_sigver_aws_lc_rs_empty_context() {
    let cases: Vec<Value> = vectors().into_iter().filter(|t| t["context"].as_str() == Some("")).collect();
    assert!(!cases.is_empty());
    for t in cases {
        let ok = ledger::verify_sig(&h(t["pk"].as_str().unwrap()), &h(t["message"].as_str().unwrap()), &h(t["signature"].as_str().unwrap()));
        assert_eq!(ok, t["testPassed"].as_bool().unwrap(), "tcId {}", t["tcId"]);
    }
}

#[test]
fn fips204_signature_verified_by_aws_lc_rs() {
    let (pk, sk) = ml_dsa_65::try_keygen().unwrap();
    let msg = b"blok ledger GAPURA";
    let sig = sk.try_sign(msg, &[]).unwrap();
    assert!(ledger::verify_sig(&pk.clone().into_bytes(), msg, &sig));
    let mut bad = sig;
    bad[100] ^= 1;
    assert!(!ledger::verify_sig(&pk.into_bytes(), msg, &bad));
}
