//! nmap XML (-oX). A DOCTYPE is refused outright: no DTDs, no entities, no
//! external resolution. Depth and event counts are capped.

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::error::{AppError, Result};

use crate::validate;

use super::model::{add_hostname, clean, proto, service_name, Host, Service};

const MAX_XML_DEPTH: usize = 64;
const MAX_XML_EVENTS: usize = 2_000_000;

fn xml_err(e: impl std::fmt::Display) -> AppError {
    AppError::Rejected(format!("invalid nmap XML: {e}"))
}

fn attr(e: &BytesStart, key: &str) -> Result<String> {
    for a in e.attributes() {
        let a = a.map_err(xml_err)?;
        if a.key.as_ref() == key {
            return Ok(a.normalized_value(XmlVersion::Implicit1_0).map_err(xml_err)?.into_owned());
        }
    }
    Ok(String::new())
}

#[derive(Default)]
struct XmlState {
    hosts: Vec<Host>,
    host: Option<Host>,
    port: Option<(Service, bool)>,
}

impl XmlState {
    fn element(&mut self, e: &BytesStart, empty: bool) -> Result<()> {
        match e.name().as_ref() {
            "host" => {
                self.host = Some(Host::default());
                if empty {
                    self.end_host();
                }
            }
            "address" => {
                let kind = attr(e, "addrtype")?;
                if let (Some(h), "ipv4" | "ipv6") = (self.host.as_mut(), kind.as_str()) {
                    if h.ip.is_none() {
                        h.ip = validate::ip(&attr(e, "addr")?).ok();
                    }
                }
            }
            "hostname" => {
                let name = attr(e, "name")?;
                if let Some(h) = self.host.as_mut() {
                    add_hostname(h, &name);
                }
            }
            "port" => {
                let port = attr(e, "portid")?.parse::<u16>().ok();
                let proto = proto(&attr(e, "protocol")?);
                self.port = match (port, proto) {
                    (Some(port), Some(proto)) => Some((
                        Service {
                            port,
                            proto,
                            service: "unknown".into(),
                            product: String::new(),
                            version: String::new(),
                            extra: String::new(),
                        },
                        false,
                    )),
                    _ => None,
                };
                if empty {
                    self.end_port();
                }
            }
            "state" => {
                if let Some((_, open)) = self.port.as_mut() {
                    *open = attr(e, "state")? == "open";
                }
            }
            "service" => {
                if let Some((s, _)) = self.port.as_mut() {
                    s.service = service_name(&attr(e, "name")?, &attr(e, "tunnel")?);
                    s.product = clean(&attr(e, "product")?, 120);
                    s.version = clean(&attr(e, "version")?, 80);
                    s.extra = clean(&attr(e, "extrainfo")?, 120);
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn end_port(&mut self) {
        if let (Some((s, true)), Some(h)) = (self.port.take(), self.host.as_mut()) {
            h.services.push(s);
        }
    }

    fn end_host(&mut self) {
        if let Some(h) = self.host.take() {
            self.hosts.push(h);
        }
    }
}

pub(super) fn parse_xml(text: &str) -> Result<Vec<Host>> {
    let mut reader = Reader::from_str(text);
    let mut st = XmlState::default();
    let mut depth = 0usize;
    let mut events = 0usize;
    loop {
        events += 1;
        if events > MAX_XML_EVENTS {
            return Err(AppError::Rejected("nmap XML has too many elements".into()));
        }
        match reader.read_event().map_err(xml_err)? {
            Event::DocType(_) => {
                return Err(AppError::Rejected("XML with a DOCTYPE is refused (no DTDs or entities)".into()))
            }
            Event::Start(e) => {
                depth += 1;
                if depth > MAX_XML_DEPTH {
                    return Err(AppError::Rejected("nmap XML is nested too deeply".into()));
                }
                st.element(&e, false)?;
            }
            Event::Empty(e) => st.element(&e, true)?,
            Event::End(e) => {
                depth = depth.saturating_sub(1);
                match e.name().as_ref() {
                    "port" => st.end_port(),
                    "host" => st.end_host(),
                    _ => {}
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(st.hosts)
}
