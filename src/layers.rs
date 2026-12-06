#[derive(Clone, Copy)]
pub struct Layer {
    pub id: u8,
    pub short: &'static str,
    pub tag: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub crates: &'static [&'static str],
}

pub const LAYERS: &[Layer] = &[
    Layer {
        id: 5,
        short: "Applications & UI/UX",
        tag: "LAYER 5 // APPLICATIONS & UI/UX",
        title: "Cross-Platform Clients & Headless Nodes",
        desc: "Thin presentation shells and operational binaries that communicate with the runtime daemon via structured IPC and snapshot+delta state synchronization.",
        crates: &[
            "apps/desktop (Slint 1.16)",
            "apps/android (Compose + JNI)",
            "apps/daemon (Headless Core)",
            "apps/emergency-node (Solar Repeater)",
            "apps/cli (siar CLI)",
            "apps/root-ceremony (FROST DKG)",
        ],
    },
    Layer {
        id: 4,
        short: "Services & App Core",
        tag: "LAYER 4 // HIGH-LEVEL SERVICES & DECOUPLED APP CORE",
        title: "Renderer-Free StateHub & Domain Services",
        desc: "Decoupled application core, finite-state machines, messaging/group engines, realtime AV1/Opus calls, and swarm blob transfers—independent of UI toolkits.",
        crates: &[
            "siar-app-core",
            "siar-ui-model",
            "siar-ui-state",
            "siar-ui-slint",
            "siar-ui-sync",
            "siar-messaging",
            "siar-calls",
            "siar-files",
            "siar-admin",
            "siar-identity-multidevice",
        ],
    },
    Layer {
        id: 3,
        short: "Routing, Policy & DTN",
        tag: "LAYER 3 // ROUTING, POLICY, POWER & DTN ENGINE",
        title: "Autonomous Path Selection & Store-Carry-Forward",
        desc: "Multi-metric routing policy engine, battery and thermal throttling, link state probes, Spray-and-Wait DTN bundle forwarding, and P0–P4 emergency SOS priority classes.",
        crates: &[
            "siar-routing-policy",
            "siar-power",
            "siar-connectivity",
            "siar-dtn-bundle",
            "siar-emergency",
            "siar-emergency-service",
        ],
    },
    Layer {
        id: 2,
        short: "Storage, Crypto & Runtime",
        tag: "LAYER 2 // STORAGE, CRYPTO, RUNTIME & RELIABILITY",
        title: "Cryptographic Sovereignty & Durable State",
        desc: "Ed25519/X25519 AEAD, RFC 9420 MLS group encryption, FROST & post-quantum ML-DSA, ingress abuse quotas, BLAKE3 Merkle DAGs, and WAL crash recovery.",
        crates: &[
            "siar-crypto",
            "siar-crypto-mls",
            "siar-crypto-advanced",
            "siar-abuse",
            "siar-storage",
            "siar-runtime",
            "siar-backup",
            "siar-blob-manifest",
            "siar-crash-recovery",
            "siar-event-log",
        ],
    },
    Layer {
        id: 1,
        short: "Transport & Wire Protocols",
        tag: "LAYER 1 // TRANSPORT & WIRE PROTOCOLS",
        title: "Multi-Radio Physical & Wire Abstraction",
        desc: "Postcard wire codec, versioned capability negotiation, pooled connection sockets, and pluggable physical radio transports across BLE, Wi-Fi Direct, Wi-Fi Aware, and RFCOMM.",
        crates: &[
            "siar-protocol",
            "siar-protocol-ext",
            "siar-capability",
            "siar-transport",
            "siar-transport-ble",
            "siar-transport-bluetooth-classic",
            "siar-transport-wifi-direct",
            "siar-transport-wifi-aware",
        ],
    },
];

pub fn find_layer(id: u8) -> Option<&'static Layer> {
    LAYERS.iter().find(|layer| layer.id == id)
}
