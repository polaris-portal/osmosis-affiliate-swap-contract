use cosmwasm_std::{Addr, Uint128};
use cw_storage_plus::Item;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct Config {
    pub owner: Addr,
    pub affiliate_addr: Addr,
    pub affiliate_bps: u16,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub enum PendingSwapKind {
    Single,
    Split,
    ExactOut,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, JsonSchema)]
pub struct SwapReplyState {
    pub original_sender: Addr,
    pub token_out_denom: String,
    pub kind: PendingSwapKind,
    // For ExactOut swaps, this stores the fixed output amount we need to send to user
    // For ExactIn swaps, this is None and we get the amount from the swap response
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_out_amount: Option<Uint128>,
}

pub const CONFIG: Item<Config> = Item::new("config");
pub const SWAP_REPLY_STATE: Item<SwapReplyState> = Item::new("swap_reply_state");
