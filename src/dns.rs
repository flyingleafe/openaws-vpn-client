use crate::config::Config;
use crate::logger::Logger;
use domain::base::iana::Class;
use domain::base::{Dname, Rtype};
use domain::rdata::A;
use rand::prelude::*;
use std::net::IpAddr;
use std::ops::Deref;
use std::rc::Rc;
use std::str::FromStr;
use std::sync::Arc;
use tokio::runtime::Runtime;

#[allow(dead_code)]
pub struct DnsResolver {
    pub config: Rc<Config>,
    pub log: Arc<dyn Logger>,
    pub runtime: Arc<Runtime>,
}

impl DnsResolver {
    pub fn new(config: Rc<Config>, log: Arc<dyn Logger>, runtime: Arc<Runtime>) -> Self {
        Self {
            config,
            log,
            runtime,
        }
    }

    #[allow(dead_code)]
    fn resolve_to_ip_list(&self, remote: String) -> Vec<IpAddr> {
        resolve_to_ip_list_impl(remote, &*self.log, &self.runtime)
    }

    pub fn resolve_addresses(&self) {
        let remote = self.config.remote.lock().unwrap().deref().clone().unwrap();
        let all = resolve_remote(&remote.0, &*self.log, &self.runtime);
        let mut br = self.config.addresses.lock().unwrap();
        *br = Some(all);
    }
}

pub fn resolve_remote(remote_host: &str, log: &dyn Logger, runtime: &Runtime) -> Vec<IpAddr> {
    let random_start = rng_domain();
    let remote_with_rng_domain = format!("{}.{}", random_start, remote_host);

    let mut all = resolve_to_ip_list_impl(remote_with_rng_domain.clone(), log, runtime);
    if all.is_empty() {
        log.append(&format!("Unable to resolve any addresses at '{}'.", remote_with_rng_domain));
        log.append("Attempting to resolve without any randomized domain...");
        all = resolve_to_ip_list_impl(remote_host.to_string(), log, runtime);
    }

    all
}

fn resolve_to_ip_list_impl(remote: String, log: &dyn Logger, runtime: &Runtime) -> Vec<IpAddr> {
    log.append(&format!("Looking up into '{}'...", remote));

    let resolver = domain::resolv::StubResolver::new();
    let d: domain::base::Dname<Vec<u8>> = Dname::from_str(&remote).unwrap();
    let r = runtime
        .block_on(async { resolver.query((d, Rtype::A, Class::In)).await })
        .unwrap();

    let msg = r.into_message();
    let ans = msg.answer().unwrap().limit_to::<A>();
    let all = ans
        .filter(|v| v.is_ok())
        .map(|v| v.unwrap())
        .map(|v| v.into_data())
        .map(|v| v.addr())
        .map(|v| IpAddr::V4(v))
        .inspect(|v| log.append(&format!("Resolved '{}'.", v)))
        .collect::<Vec<_>>();
    all
}

fn rng_domain() -> String {
    let mut rng = thread_rng();
    let mut bts = [0u8; 12];
    rng.fill_bytes(&mut bts);
    hex::encode(bts)
}
