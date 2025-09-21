/*
 * @Description:
 * @Author: kay
 * @Date: 2022-03-17 10:26:05
 * @LastEditTime: 2022-06-16 10:40:46
 * @LastEditors: kay
 */

use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::UnorderedMap;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::PublicKey;

#[derive(Clone, PartialEq, BorshDeserialize, BorshSerialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct EvaluationCoefficient {
    pub min_credibility: u32,
    pub max_credibility: u32,
    pub middle_credibility: u32,
    pub range_crediblility: u32,
    pub success_step: u32,
    pub do_evil_step: u32,
    pub exception_step: u32,
}

/// Threshold
///
/// - credibility_weight_threshold: the message verification threshold，if the
/// credibility of all grouped messages is less than this value, the
/// consistency result cannot be derived and the current message verification
/// cannot pass.
/// - min_selected_threshold: in credibility selection, when the nodes greater
/// than `min_selected_threshold` has the probability of being selected.
/// - trustworthy_threshold: the nodes with crediblity greater than
/// `trustworthy_threshold` are called trustworthy nodes.
#[derive(Clone, PartialEq, BorshDeserialize, BorshSerialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct Threshold {
    pub credibility_weight_threshold: u32,
    pub min_seleted_threshold: u32,
    pub trustworthy_threshold: u32,
}

/// CredibilitySelectionRatio
///
/// The ratio of credibility selection in total selection
/// - upper_limit: the upper_limit ratio of credibility selection in total selection
/// - lower_limit: the lower_limit ratio of credibility selection in total selection
#[derive(Clone, PartialEq, BorshDeserialize, BorshSerialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct CredibilitySelectionRatio {
    pub upper_limit: u32,
    pub lower_limit: u32,
}

#[derive(BorshDeserialize, BorshSerialize)]
pub struct Evaluation {
    // SETUP CONTRACT STATE
    pub current_validators: Vec<PublicKey>,
    pub validators_credibility: UnorderedMap<PublicKey, u32>,
    pub threshold: Threshold,
    pub credibility_selection_ratio: CredibilitySelectionRatio,
    pub evaluation_coefficient: EvaluationCoefficient,
    pub initial_credibility_value: u32,
    pub selected_number: u8,
}

#[derive(Clone, PartialEq, BorshDeserialize, BorshSerialize, Debug)]
pub struct Selector {
    pub low: u32,
    pub high: u32,
    pub selected: bool,
    pub pk: PublicKey,
}

impl Selector {
    pub fn contains(&self, value: u32) -> bool {
        if value >= self.low && value < self.high {
            true
        } else {
            false
        }
    }
}

pub trait EvaluationCore {
    /// @notice Called from cross-chain node for re-selecting nodes for this time stage.
    ///
    /// @dev Refresh the begining and end of the current time stage if the current period ended.
    /// Cross contract call to `cross-chain protocol contract` to `reload_validators` new nodes
    fn select_validators(&mut self);

    /// @notice Called from `msg-verify`. Update node credibility by node behaviors after message verification.
    ///
    /// @dev Use node credibility evaluation algorithm.
    ///
    /// @param trusted, validators delivering the trusted message;
    /// @param untrusted, validators delivering the untrusted message;
    /// @param exeception, validators did not reach any agreement with verification message.
    //   fn update_validator_credibility(
    //       &mut self,
    //       trusted: Vec<PublicKey>,
    //       untrusted: Vec<PublicKey>,
    //       exeception: Vec<(Vec<PublicKey>, u32)>,
    //   );

    /// @notice Called from `msg-verify`. Update node credibility by node behaviors after message verification.
    ///
    /// @dev Use node credibility evaluation algorithm.
    ///
    /// #param node_behaviors The behavior for nodes delivering one message. `True` means valid, `False` means invalid.
    // fn handle_exeception(&mut self, exeception_nodes: Vec<(PublicKey, u32)>);

    /// @notice Called from `msg verify contract` to get the credibilities of validators to take weighted aggregation verification of messages
    ///
    /// @dev
    /// @param nodes Validators
    fn get_validators(&self, validators: Option<Vec<PublicKey>>) -> Vec<(PublicKey, u32)>;

    /// @notice Called from off-chain nodes to register themselves as the cross chain nodes.
    /// Get node address through `env::signer_account_id()`.
    fn register_validator(&mut self, validator: PublicKey);

    /// @notice Called from off-chain nodes to unregister.
    /// Get node address through `env::signer_account_id()`.
    fn unregister_validator(&mut self, validator: PublicKey);

    /// set the value of the credibility of the newly added validator
    fn set_initial_credibility(&mut self, value: u32);
}
