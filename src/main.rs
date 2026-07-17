use digest::Digest;
use rayon::prelude::*;
use sha2::{Sha256, Digest as Sha2Digest};
use shabal::{Shabal256, Digest as ShabalDigest};
use std::{env, fs, sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc}, time::Instant};

const TARGET: [u8; 32] = [0xfd,0xec,0x17,0x8d,0x06,0xa8,0x1b,0x3b,0x4f,0xf1,0x99,0xca,0x43,0x08,0x2a,0xb5,0x8b,0x32,0x8c,0xd7,0x99,0x64,0x0d,0xda,0xc7,0x26,0xb7,0x1f,0xb0,0xb3,0xeb,0xd0];

fn toggle(c: u8) -> Option<u8> { if c.is_ascii_lowercase(){Some(c.to_ascii_uppercase())} else if c.is_ascii_uppercase(){Some(c.to_ascii_lowercase())} else {None} }
fn prefixes(word: &[u8]) -> Vec<Vec<u8>> {
    if word.is_empty() { return vec![]; }
    let mut cap=word.to_vec(); if cap[0].is_ascii_alphabetic(){cap[0]=cap[0].to_ascii_uppercase();}
    let start=cap.len().saturating_sub(3); let mut out=Vec::new();
    for i in start..cap.len() { if let Some(t)=toggle(cap[i]) { let mut x=cap.clone(); x[i]=t; out.push(x); } }
    out
}
fn shabal(x: &[u8]) -> [u8;32] { Shabal256::digest(x).into() }
fn main() {
    let path=env::args().nth(1).unwrap_or_else(|| "rockyou.txt".into());
    let data=fs::read(&path).expect("read wordlist");
    let words: Vec<&[u8]>=data.split(|&b| b==b'\n').map(|x| x.strip_suffix(b"\r").unwrap_or(x)).collect();
    let prefixes_n: u64=words.iter().map(|w| prefixes(w).len() as u64).sum();
    eprintln!("words={} toggle-prefixes={} candidates={}", words.len(), prefixes_n, prefixes_n*1000);
    let found=Arc::new(AtomicBool::new(false)); let tested=AtomicU64::new(0); let hit=Arc::new(std::sync::Mutex::new(None::<Vec<u8>>)); let start=Instant::now();
    words.par_iter().for_each(|w| {
        if found.load(Ordering::Relaxed){return}
        for p in prefixes(w) {
            for n in 0..1000u16 { if found.load(Ordering::Relaxed){return}; let mut c=p.clone(); c.extend_from_slice(&[b'0'+(n/100) as u8,b'0'+((n/10)%10) as u8,b'0'+(n%10) as u8]);
                if shabal(&c)==TARGET { *hit.lock().unwrap()=Some(c); found.store(true,Ordering::Relaxed); return; }
            }
            let n=tested.fetch_add(1000,Ordering::Relaxed)+1000;
            if n%10_000_000==0 { eprintln!("tested={} rate={:.0}/s elapsed={:.1}s",n,n as f64/start.elapsed().as_secs_f64(),start.elapsed().as_secs_f64()); }
        }
    });
    let winner=hit.lock().unwrap().clone();
    if let Some(p)=winner.as_ref() { let target=shabal(p); let final_hash=Sha256::digest(p); println!("password={}",String::from_utf8_lossy(p)); println!("target={}",hex(&target)); println!("omniCTF{{{}}}",hex(&final_hash)); }
    else { println!("no match after {} candidates",tested.load(Ordering::Relaxed)); }
}
fn hex(x:&[u8])->String{x.iter().map(|b|format!("{b:02x}")).collect()}
#[cfg(test)] mod tests { use super::*; fn s(x:&str)->Vec<String>{prefixes(x.as_bytes()).into_iter().map(|b|String::from_utf8(b).unwrap()).collect()}
 #[test] fn mutations(){assert_eq!(s("password"),["PasswOrd","PasswoRd","PassworD"]);assert_eq!(s("abc1"),["ABc1","AbC1"]);assert_eq!(s("12ab"),["12Ab","12aB"]);assert!(s("abc123").is_empty());}
 #[test] fn vector(){assert_eq!(hex(&shabal(b"helloworld")),"d945dee21ffca23ac232763aa9cac6c15805f144db9d6c97395437e01c8595a8");}
}
