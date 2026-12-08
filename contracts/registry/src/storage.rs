use soroban_sdk::{contracttype, Address, BytesN, String};

/// Storage keys for the registry contract.
///
/// `Entry` is stored in **persistent** storage (contracts may live for years);
/// everything else is **instance** storage tied to the contract instance.
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Administrator address (instance).
    Admin,
    /// Optional SAC token used to pay the registration fee (instance).
    FeeToken,
    /// Registration fee amount in the fee token's smallest unit (instance).
    FeeAmount,
    /// Monotonic id counter for new entries (instance).
    NextId,
    /// A registered contract entry, keyed by id (persistent).
    Entry(u32),
}

/// A decoded, indexer-friendly description of a registered Soroban contract.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractEntry {
    /// Monotonic id assigned on registration.
    pub id: u32,
    /// Address that owns (and may update / transfer) this entry.
    pub owner: Address,
    /// The Soroban contract being indexed.
    pub contract_id: Address,
    /// Human readable display name.
    pub name: String,
    /// URL to the contract's source code (repo, gist, ...).
    pub source_url: String,
    /// Claimed Wasm hash of the deployed contract executable.
    pub wasm_hash: BytesN<32>,
    /// Ledger sequence at which the entry was created.
    pub registered_at_ledger: u32,
    /// Ledger sequence of the last `update`.
    pub updated_at_ledger: u32,
    /// Whether the entry is active (indexer should poll it).
    pub active: bool,
}
