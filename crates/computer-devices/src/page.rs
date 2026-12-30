use std::collections::{HashMap, HashSet};

use serde::Deserialize;
use unicode_normalization::UnicodeNormalization;

use crate::{Identity, Pairing};

/// A service pairing generation. It is not a fingerprint or a local pairing number.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PairingId(String);

impl PairingId {
    /// Validate the service's opaque printable ASCII identifier, without trimming.
    pub fn new(id: &str) -> Option<Self> {
        ((1..=128).contains(&id.len()) && id.bytes().all(|b| (0x20..=0x7e).contains(&b)))
            .then(|| Self(id.to_owned()))
    }

    /// The original identifier, as sent by the service.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A displayed identity, with the original fingerprint even when there is a name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer {
    /// The original pairing fingerprint.
    pub fingerprint: Pairing,
    /// The name from the computer; `None` calls for a generic label with the fingerprint.
    pub name: Option<String>,
    /// Another displayed identity has the same name; distinguish them before a choice.
    pub duplicate_name: bool,
    /// Two identities share the first eight characters. Show the full fingerprint
    /// wherever a short mark would otherwise identify this device.
    pub duplicate_prefix: bool,
}

/// The service's kind of paired device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceClass {
    /// A computer peer.
    Computer,
    /// A phone peer.
    Phone,
    /// A simulator peer.
    Sim,
    /// An unrecognized kind. Never a mutation target.
    #[serde(other)]
    Unknown,
}

/// A peer and the exact generation of its pairing with the page's computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairedPeer {
    /// The displayed identity.
    pub peer: Peer,
    /// The service's device class.
    pub class: DeviceClass,
    /// The original service generation.
    pub pairing_id: PairingId,
}

/// A row on the computer's device list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    /// Peer and generation.
    pub paired: PairedPeer,
    /// This is the authenticated phone on which the page is open.
    pub this_phone: bool,
    /// This device is the account's main computer.
    pub main: bool,
    /// Whether the service reports a connection.
    pub connected: bool,
    /// Last-seen time in server milliseconds, if supplied.
    pub last_seen_ms: Option<u64>,
    /// The service's offer; not itself permission to issue a call.
    pub unpair: Offer,
}

/// A missing link between two distinct computer peers of this page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingLink {
    /// First endpoint in the service's order.
    pub left: PairedPeer,
    /// Second endpoint in the service's order.
    pub right: PairedPeer,
    /// The service's offer; not itself permission to issue a call.
    pub introduce: Offer,
}

/// An exact offer or reason encountered on the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Offer {
    /// Available without a local signature.
    Yes,
    /// Available with the interactive approval key (unpair only).
    Check,
    /// This is the requesting phone.
    #[serde(rename = "self")]
    ThisPhone,
    /// The computer is not signed in.
    NotSignedIn,
    /// The service does not offer it now.
    Unavailable,
    /// Absent or not recognized; never a positive offer.
    #[default]
    #[serde(other)]
    Unknown,
}

/// The last fully validated reading, which may be read-only.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    /// The connected computer and its current name, if supplied.
    pub computer: Peer,
    /// The account's main computer, if supplied. Not an action.
    pub main: Option<Peer>,
    /// The requesting phone's original pairing generation.
    pub own_pairing_id: PairingId,
    /// The paired devices in the service's order.
    pub devices: Vec<Device>,
    /// Validated missing links in the service's order.
    pub missing_links: Vec<MissingLink>,
    /// The service's rename offer.
    pub rename: Offer,
    /// Authenticated server milliseconds sampled for this reading.
    pub served_at_ms: u64,
}

#[derive(Deserialize)]
struct WirePeer {
    fingerprint: String,
    name: Option<String>,
}

impl WirePeer {
    fn validated(self) -> Option<Peer> {
        Some(Peer {
            fingerprint: Pairing::new(&self.fingerprint)?,
            name: self.name,
            duplicate_name: false,
            duplicate_prefix: false,
        })
    }
}

#[derive(Default, Deserialize)]
struct Can {
    #[serde(default)]
    rename: Offer,
    #[serde(default)]
    unpair: Offer,
    #[serde(default)]
    introduce: Offer,
}

#[derive(Deserialize)]
struct WireDevice {
    #[serde(flatten)]
    peer: WirePeer,
    class: DeviceClass,
    pairing_id: String,
    connected: bool,
    last_seen_ms: Option<u64>,
    #[serde(default)]
    can: Can,
}

#[derive(Deserialize)]
struct WireLink {
    left: String,
    right: String,
    state: String,
    #[serde(default)]
    can: Can,
}

#[derive(Deserialize)]
struct WirePage {
    computer: WirePeer,
    phone: String,
    main: Option<WirePeer>,
    devices: Vec<WireDevice>,
    missing_links: Vec<WireLink>,
    served_at_ms: u64,
    #[serde(default)]
    can: Can,
}

impl Page {
    pub(crate) fn read(body: &str, identity: &Identity) -> Option<Self> {
        let wire: WirePage = serde_json::from_str(body).ok()?;
        let mut computer = wire.computer.validated()?;
        if computer.fingerprint != identity.computer || wire.phone != identity.phone.as_str() {
            return None;
        }
        let mut main = match wire.main {
            Some(peer) => Some(peer.validated()?),
            None => None,
        };
        if main
            .as_ref()
            .is_some_and(|peer| peer.fingerprint == identity.phone)
        {
            return None;
        }
        let mut devices = Vec::new();
        let mut by_fingerprint = HashMap::new();
        let mut own_pairing_id = None;
        for row in wire.devices {
            let peer = row.peer.validated()?;
            let pairing_id = PairingId::new(&row.pairing_id)?;
            if peer.fingerprint == identity.computer
                || by_fingerprint
                    .insert(peer.fingerprint.as_str().to_owned(), devices.len())
                    .is_some()
            {
                return None;
            }
            let this_phone = peer.fingerprint == identity.phone;
            if this_phone {
                if row.class != DeviceClass::Phone || row.can.unpair != Offer::ThisPhone {
                    return None;
                }
                own_pairing_id = Some(pairing_id.clone());
            } else if row.can.unpair == Offer::ThisPhone {
                return None;
            }
            let is_main = main
                .as_ref()
                .is_some_and(|main| main.fingerprint == peer.fingerprint);
            if is_main && row.class != DeviceClass::Computer {
                return None;
            }
            devices.push(Device {
                paired: PairedPeer {
                    peer,
                    class: row.class,
                    pairing_id,
                },
                this_phone,
                main: is_main,
                connected: row.connected,
                last_seen_ms: row.last_seen_ms,
                unpair: row.can.unpair,
            });
        }
        let own_pairing_id = own_pairing_id?;
        mark_duplicates(&mut computer, main.as_mut(), &mut devices);
        let mut missing_links = Vec::new();
        let mut seen = HashSet::new();
        for link in wire.missing_links {
            let (&left, &right) = (
                by_fingerprint.get(&link.left)?,
                by_fingerprint.get(&link.right)?,
            );
            if left == right || !seen.insert((left.min(right), left.max(right))) {
                return None;
            }
            let (left, right) = (&devices[left].paired, &devices[right].paired);
            if left.class != DeviceClass::Computer || right.class != DeviceClass::Computer {
                return None;
            }
            if link.state == "not_paired" {
                missing_links.push(MissingLink {
                    left: left.clone(),
                    right: right.clone(),
                    introduce: link.can.introduce,
                });
            }
        }
        Some(Self {
            computer,
            main,
            own_pairing_id,
            devices,
            missing_links,
            rename: wire.can.rename,
            served_at_ms: wire.served_at_ms,
        })
    }
}

fn mark_duplicates(computer: &mut Peer, main: Option<&mut Peer>, devices: &mut [Device]) {
    let mut names: HashMap<String, HashSet<String>> = HashMap::new();
    let mut prefixes = HashMap::new();
    for peer in std::iter::once(&*computer)
        .chain(main.as_deref())
        .chain(devices.iter().map(|row| &row.paired.peer))
    {
        let id = peer.fingerprint.as_str();
        // The main computer can also appear among the devices. Count it once.
        prefixes
            .entry(id[..8].to_owned())
            .or_insert_with(HashSet::new)
            .insert(id.to_owned());
        if let Some(name) = &peer.name {
            names
                .entry(name.nfc().collect())
                .or_default()
                .insert(peer.fingerprint.as_str().to_owned());
        }
    }
    for peer in std::iter::once(computer)
        .chain(main)
        .chain(devices.iter_mut().map(|row| &mut row.paired.peer))
    {
        peer.duplicate_prefix = prefixes
            .get(&peer.fingerprint.as_str()[..8])
            .is_some_and(|ids| ids.len() > 1);
        peer.duplicate_name = peer.name.as_ref().is_some_and(|name| {
            names
                .get(&name.nfc().collect::<String>())
                .is_some_and(|ids| ids.len() > 1)
        });
    }
}
