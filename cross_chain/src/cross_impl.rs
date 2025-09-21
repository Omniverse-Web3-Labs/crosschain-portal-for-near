/*
 * @Description:
 * @Author: kay
 * @Date: 2022-03-14 15:21:21
 * @LastEditTime: 2022-07-01 10:46:44
 * @LastEditors: kay
 */

use crate::evaluation::{
    CredibilitySelectionRatio, Evaluation, EvaluationCoefficient, EvaluationCore, Selector,
    Threshold,
};
use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{LookupMap, UnorderedMap, UnorderedSet};
use near_sdk::json_types::Base64VecU8;
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::serde_json::{self, json, Value};
use near_sdk::{
    env, ext_contract, log, near_bindgen, AccountId, Balance, BorshStorageKey, Gas, PanicOnDefault,
    Promise, PromiseResult, PublicKey,
};
use protocol_sdk::{Content, Context, Message, SQoS, Session};
use std::collections::{HashMap, HashSet};
use std::convert::TryInto;

const CHAIN_NAME: &str = "NEAR";
const GAS_FOR_CALLBACK: Gas = Gas(5_000_000_000_000);
const GAS_FOR_EXEC_CONTRACT: Gas = Gas(30_000_000_000_000);
const NO_DEPOSIT: Balance = 0;
pub const PRECISION: u32 = 10_000;

#[derive(Clone, PartialEq, BorshDeserialize, BorshSerialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct MessageKey {
    pub chain: String,
    pub id: u64,
}

#[derive(Clone, PartialEq, BorshDeserialize, BorshSerialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct CountKey {
    chain: String,
    pk: PublicKey,
}

#[ext_contract(ext_self)]
pub trait MyContract {
    fn callback(&mut self) -> String;
}

#[derive(Clone, BorshDeserialize, BorshSerialize, Serialize, Deserialize, Debug)]
#[serde(crate = "near_sdk::serde")]
pub struct GroupCredibility {
    // message: Message,
    pub message: Message,
    pub group_credibility_value: u64,
    pub credibility_weight: u32,
    pub validators: Vec<PublicKey>,
}

#[derive(BorshSerialize, BorshStorageKey)]
enum StorageKey {
    Locker,
    PendingMessage,
    ExecutableMessage,
    FinalReceivedMessageID,
    SentMessage,
    LastestMessageId,
    SentMessageCount,
}

#[near_bindgen]
#[derive(BorshDeserialize, BorshSerialize, PanicOnDefault)]
pub struct CrossChain {
    pub owner: AccountId,
    pub lockers: UnorderedSet<AccountId>,
    pub pending_message: UnorderedMap<MessageKey, HashMap<String, GroupCredibility>>,
    pub executable_message: UnorderedMap<MessageKey, Message>,
    pub final_received_message_id: LookupMap<CountKey, u64>,
    pub sent_message: LookupMap<MessageKey, Message>,
    pub latest_message_id: LookupMap<String, u64>,
    pub sent_message_count: LookupMap<String, u64>,
    pub evaluation: Evaluation,
}

#[near_bindgen]
impl CrossChain {
    // Init contract
    #[init]
    pub fn new_default(owner: AccountId) -> Self {
        let initial_credibility_value = 4000;
        let threshold = Threshold {
            credibility_weight_threshold: 4000,
            min_seleted_threshold: 3500,
            trustworthy_threshold: 3500,
        };
        let selected_number = 13u8;
        let credibility_selection_ratio = CredibilitySelectionRatio {
            upper_limit: 8000,
            lower_limit: 6000,
        };
        let evaluation_coefficient = Self::new_default_coefficient();
        Self::new(
            owner,
            threshold,
            credibility_selection_ratio,
            evaluation_coefficient,
            initial_credibility_value,
            selected_number,
        )
    }

    #[init]
    pub fn new(
        owner: AccountId,
        threshold: Threshold,
        credibility_selection_ratio: CredibilitySelectionRatio,
        evaluation_coefficient: EvaluationCoefficient,
        initial_credibility_value: u32,
        selected_number: u8,
    ) -> Self {
        let evaluation = Evaluation {
            threshold,
            credibility_selection_ratio,
            evaluation_coefficient,
            current_validators: Vec::new(),
            validators_credibility: UnorderedMap::new(b"v"),
            initial_credibility_value,
            selected_number,
        };
        Self {
            owner,
            lockers: UnorderedSet::new(StorageKey::Locker),
            // validator: UnorderedSet::new(b"v"),
            pending_message: UnorderedMap::new(StorageKey::PendingMessage),
            executable_message: UnorderedMap::new(StorageKey::ExecutableMessage),
            final_received_message_id: LookupMap::new(StorageKey::FinalReceivedMessageID),
            sent_message: LookupMap::new(StorageKey::SentMessage),
            latest_message_id: LookupMap::new(StorageKey::LastestMessageId),
            sent_message_count: LookupMap::new(StorageKey::SentMessageCount),
            evaluation,
        }
    }

    pub fn set_owner(&mut self, owner: AccountId) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.owner = owner;
    }

    pub fn register_locker(&mut self, locker: AccountId) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        assert!(!self.lockers.contains(&locker), "Cross: already registered");
        self.lockers.insert(&locker);
    }

    pub fn unregister_locker(&mut self, locker: AccountId) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        assert!(self.lockers.contains(&locker), "Cross: not register");
        self.lockers.remove(&locker);
    }

    /// Called by validators to insert new cross message from other block chain.
    ///
    /// ## Parameters
    ///
    /// - `id` unique identification of received message
    /// - `from_chain` from chain name
    /// - `to_chain` to chain name, from this chain is "NEAR"
    /// - `sender` sender account
    /// - `content` message content
    pub fn receive_message(&mut self, id: u64, message: Message) {
        let pk = env::signer_account_pk();
        self.assert_validator(&pk);

        let message_hash = message.to_hash();
        /*TODO check signature*/
        let count_key = CountKey {
            chain: message.from_chain.clone(),
            pk: pk.clone(),
        };
        // let next_received_id = self.final_received_message_id.get(&pk).unwrap() + 1;
        let latest_message_id = self.latest_message_id.get(&message.from_chain).unwrap_or(0);
        if id == latest_message_id + 1 {
            self.latest_message_id.insert(&message.from_chain, &id);
        }
        if id > latest_message_id + 1 {
            panic!("Cross: id not <= {}", latest_message_id + 1);
        }

        let final_received_message_id = self.final_received_message_id.get(&count_key).unwrap_or(0);
        assert!(id != final_received_message_id, "Cross: already received");
        let key = MessageKey {
            chain: message.from_chain.clone(),
            id,
        };
        // 前面存在有节点未完成搬运时帮其搬运，得确保搬运消息存在，防止重复搬运
        if id < final_received_message_id
            || (id < latest_message_id + 1 && final_received_message_id == 0)
        {
            match self.pending_message.get(&key) {
                None => {
                    panic!("Cross: this message has completed");
                }
                _ => {}
            }
        }

        if id > final_received_message_id {
            self.final_received_message_id.insert(&count_key, &id);
        }
        let validator_credibility = self.evaluation.validators_credibility.get(&pk).unwrap();
        match self.pending_message.get(&key) {
            Some(mut map) => {
                if map.contains_key(&message_hash) {
                    let groups: &mut GroupCredibility = map.get_mut(&message_hash).unwrap();
                    assert!(!groups.validators.contains(&pk), "Cross: already insert");
                    groups.group_credibility_value += validator_credibility as u64;
                    groups.validators.push(pk);
                } else {
                    map.insert(
                        message_hash,
                        GroupCredibility {
                            message: message.clone(),
                            group_credibility_value: validator_credibility as u64,
                            credibility_weight: 0,
                            validators: vec![pk],
                        },
                    );
                }
                self.pending_message.insert(&key, &map);
            }
            None => {
                let mut ms = HashMap::new();
                ms.insert(
                    message_hash,
                    GroupCredibility {
                        message: message.clone(),
                        group_credibility_value: validator_credibility as u64,
                        credibility_weight: 0,
                        validators: vec![pk],
                    },
                );
                self.pending_message.insert(&key, &ms);
            }
        }
        // let len = self.pedding_message.get(&id)
        // let len = self.pending_message.get(&key).unwrap().len();
        let mut len: usize = 0;
        let mut total_credibility: u64 = 0;
        for (_, group) in self.pending_message.get(&key).unwrap() {
            len += group.validators.len();
            total_credibility += group.group_credibility_value;
        }
        if len >= self.evaluation.current_validators.len() {
            log!(
                "the number of validators: {}",
                self.evaluation.current_validators.len()
            );
            let (trusted, untrusted, exeception) = self.msg_verify(&key, total_credibility);
            self.update_validator_credibility(trusted, untrusted, exeception);
            self.pending_message.remove(&key);
            log!("message reception is completed");
        }
    }

    /// Called by anyone to execute message
    ///
    /// ## Parameters
    ///
    /// - `from_chain` from chain name
    /// - `id` unique identification of message
    pub fn execute_message(&mut self, from_chain: String, id: u64) {
        let key = MessageKey {
            chain: from_chain,
            id,
        };
        if self.executable_message.get(&key).is_none() {
            log!("Already executed");
            return;
        }
        // TODO 执行合约失败时这条 message 需要处理
        let message = self.executable_message.remove(&key).unwrap();
        let promise = Promise::new(message.content.contract.parse().unwrap());
        let data: Base64VecU8;

        let context = Context {
            id: id,
            from_chain: message.from_chain,
            sender: message.sender,
            signer: message.signer,
            contract_id: message.content.contract.clone(),
            action: message.content.action.clone(),
            sqos: message.sqos,
            session: message.session,
        };
        // let payload = Payload::decode(&message.content.data);
        let mut map = serde_json::Map::new();
        map.insert("payload".to_string(), json!(message.content.data));
        map.insert("context".to_string(), json!(context));

        // let mut v: Value = serde_json::from_str(&message.content.data).unwrap();
        // for message
        let v = Value::Object(map);
        // v.as_object_mut()
        //     .unwrap()
        //     .insert("context".to_string(), json!(context));
        // log!("vvvvvvvvvv: {}", v);
        data = Base64VecU8::from(serde_json::to_vec(&v).unwrap());
        promise
            .function_call(
                message.content.action,
                data.into(),
                NO_DEPOSIT,
                env::prepaid_gas() - GAS_FOR_EXEC_CONTRACT,
            )
            .then(ext_self::callback(
                env::current_account_id(),
                NO_DEPOSIT,
                GAS_FOR_CALLBACK,
            ));
    }

    /// Called by locker
    ///
    /// ## Parameters
    ///
    /// - `sender` sender account
    /// - `to_chain` to chain name
    /// - `content` message content
    pub fn send_message(
        &mut self,
        to_chain: String,
        content: Content,
        session: Option<Session>,
        sqos: Option<Vec<SQoS>>,
    ) -> u64 {
        let sender = env::predecessor_account_id().to_string();
        let signer = env::signer_account_id().to_string();
        let mut id = 1;
        if self.sent_message_count.contains_key(&to_chain) {
            id = self.sent_message_count.get(&to_chain).unwrap() + 1;
        }
        assert!(
            self.lockers.contains(&env::predecessor_account_id()),
            "Cross: not register locker"
        );
        let mut session = session.unwrap_or(Session { id, callback: None });
        session.id = id;
        let message = Message {
            from_chain: CHAIN_NAME.to_string(),
            to_chain: to_chain.clone(),
            sender,
            signer,
            content,
            session: session,
            sqos: sqos.unwrap_or(Vec::new()),
        };
        self.sent_message.insert(
            &MessageKey {
                chain: to_chain.clone(),
                id,
            },
            &message,
        );
        self.sent_message_count.insert(&to_chain, &id);
        id
    }

    /// Check authority
    fn assert_validator(&self, validator: &PublicKey) {
        assert!(
            self.evaluation.current_validators.contains(&validator),
            "Cross: only validators can insert message"
        );
    }

    /// Get contract owner account id
    pub fn get_owner(&self) -> String {
        self.owner.to_string()
    }

    /// Get all locker contract account id
    pub fn get_lockers(&self) -> Vec<AccountId> {
        self.lockers.iter().collect()
    }

    /// Get all pending message
    ///
    /// ## Parameters
    /// - `from_index` is the index to start from.
    /// - `limit` is the maximum number of elements to return.
    pub fn get_pending_message(
        &self,
        from_index: u64,
        limit: u64,
    ) -> Vec<(MessageKey, Vec<(String, GroupCredibility)>)> {
        let keys = self.pending_message.keys_as_vector();
        let values = self.pending_message.values_as_vector();
        (from_index..std::cmp::min(from_index + limit, self.pending_message.len()))
            .map(|index| {
                (
                    keys.get(index).unwrap(),
                    values
                        .get(index)
                        .expect("Cross: no such cross message")
                        .into_iter()
                        .map(|(msg_hash, group)| (msg_hash, group))
                        .collect(),
                )
            })
            .collect()
    }

    pub fn get_received_message(&mut self, key: MessageKey) -> Vec<(String, GroupCredibility)> {
        match self.pending_message.get(&key) {
            Some(message) => message
                .into_iter()
                .map(|(msg_hash, group)| (msg_hash, group))
                .collect(),

            _ => Vec::new(),
        }
    }

    /// Get all executeable message
    ///
    /// ## Parameters
    /// - `from_index` is the index to start from.
    /// - `limit` is the maximum number of elements to return.
    pub fn get_executable_message(
        &self,
        from_index: u64,
        limit: u64,
    ) -> Vec<(MessageKey, Message)> {
        let keys = self.executable_message.keys_as_vector();
        let values = self.executable_message.values_as_vector();
        (from_index..std::cmp::min(from_index + limit, self.executable_message.len()))
            .map(|index| (keys.get(index).unwrap(), values.get(index).unwrap()))
            .collect()
    }

    /// Get next porting message id
    ///
    /// ## Parameters
    /// - `from_chain` from chain name
    /// - `validator` validator publick key
    pub fn get_msg_porting_task(&self, from_chain: String, validator: PublicKey) -> u64 {
        let len = self.pending_message.len();
        let final_received_message_id = self
            .final_received_message_id
            .get(&CountKey {
                chain: from_chain.clone(),
                pk: validator.into(),
            })
            .unwrap_or(0);
        if len != 0 {
            let keys = self.pending_message.keys_as_vector();
            // let mut key: MessageKey;
            for i in 0..len {
                let key = keys.get(i).unwrap();

                if key.chain != from_chain || key.id <= final_received_message_id {
                    continue;
                }
                return key.id;
            }
        }
        self.latest_message_id.get(&from_chain).unwrap_or(0) + 1
    }

    /// Get send data
    ///
    /// ## Parameters
    /// - `to_chain` to chain name
    /// - `id` unique identification of message
    pub fn get_sent_message(&self, to_chain: String, id: u64) -> Option<Message> {
        let key = MessageKey {
            chain: to_chain,
            id,
        };
        self.sent_message.get(&key)
    }

    /// Get latest message id
    pub fn get_latest_message_id(&self, from_chain: String) -> u64 {
        self.latest_message_id.get(&from_chain).unwrap_or(0)
    }

    /// Get sent message count
    pub fn get_sent_message_count(&self, to_chain: String) -> u64 {
        self.sent_message_count.get(&to_chain).unwrap_or(0)
    }

    /// Get validator lastest received message id form `from_chain` chain
    ///
    /// ## Parameters
    /// `from_chain` from chain name
    /// `validator` validator public key
    pub fn get_final_received_message_id(&self, from_chain: String, validator: PublicKey) -> u64 {
        self.final_received_message_id
            .get(&CountKey {
                chain: from_chain,
                pk: validator.into(),
            })
            .unwrap_or(0)
    }

    pub fn get_current_validators(&self) -> Vec<PublicKey> {
        self.evaluation.current_validators.clone()
    }

    pub fn set_selected_number(&mut self, number: u8) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.selected_number = number;
    }

    pub fn set_threshold(&mut self, threshold: Threshold) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.threshold = threshold;
    }

    pub fn set_credibility_selection_ratio(&mut self, ratio: CredibilitySelectionRatio) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.credibility_selection_ratio = ratio;
    }

    pub fn set_evaluation_coefficient(&mut self, coefficient: EvaluationCoefficient) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.evaluation_coefficient = coefficient;
    }

    #[private]
    pub fn callback(&mut self) {
        assert_eq!(
            env::promise_results_count(),
            1,
            "Cross: contract expected a result on the callback"
        );
        // let pk = env::signer_account_pk();
        match env::promise_result(0) {
            PromiseResult::Successful(_) => {
                log!("message executed successfully")
            }
            _ => {
                log!("message executed failed");
            }
        }
        // TODO 目前 locker 执行成功与否都选择删除消息
        // self.executable_message.remove(&key);
    }

    fn internal_credibility_selection(
        &self,
        random: Vec<u8>,
        selector: &mut Vec<Selector>,
        credibility_sum: &u32,
        expect_num: usize,
        selected_validators: &mut HashSet<PublicKey>,
    ) {
        let mut random = random;
        while selected_validators.len() < expect_num {
            let mut start = 0;
            while start < 32 {
                let test: [u8; 2] = random[start..start + 2].try_into().unwrap();
                let position = u16::from_be_bytes(test) as u64;
                // log!("slice: {:?}, origin position: {}, {}, {}", &random[start..start + 2], position, *credibility_sum, u16::MAX);
                let position = position * (*credibility_sum as u64) / (u16::MAX as u64);
                // log!("normalization: {}", position);
                let mut flag = false;
                for sel in selector.into_iter() {
                    if sel.contains(position as u32) {
                        if sel.selected {
                            flag = true;
                        } else {
                            selected_validators.insert(sel.pk.clone());
                            sel.selected = true;
                            break;
                        }
                    }
                    if flag && !sel.selected {
                        selected_validators.insert(sel.pk.clone());
                        sel.selected = true;
                        break;
                    }
                }
                if selected_validators.len() >= expect_num {
                    break;
                }
                start += 2;
            }
            random = env::sha256(&random[random.len() - 6..random.len()]);
        }
    }

    fn internal_random_selection(
        &self,
        random: Vec<u8>,
        validators: &mut Vec<Selector>,
        expect_num: &usize,
        selected_validators: &mut HashSet<PublicKey>,
    ) {
        let mut random = random;
        while selected_validators.len() < *expect_num {
            let mut start = 0;
            // let size = validators.len();
            while start < 30 {
                let test: [u8; 2] = random[start..start + 2].try_into().unwrap();
                let position = u16::from_be_bytes(test) as usize;
                // log!("slice: {:?}, origin position: {}, {}, {}", &random[start..start + 2], position, *total, u16::MAX);
                let position = position * (validators.len() as usize) / (u16::MAX as usize);
                // log!("normalizaiton position: {}", position);
                selected_validators.insert(validators.remove(position).pk);
                if selected_validators.len() >= *expect_num {
                    break;
                }
                start += 2;
            }
            random = env::sha256(&random[random.len() - 6..random.len()]);
        }
    }
}

#[near_bindgen]
impl EvaluationCore for CrossChain {
    fn set_initial_credibility(&mut self, value: u32) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.initial_credibility_value = value;
    }

    fn select_validators(&mut self) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        let validators = self.evaluation.validators_credibility.keys_as_vector();
        let credibility = self.evaluation.validators_credibility.values_as_vector();
        let mut sum = 0u32;
        let mut selector: Vec<Selector> = Vec::new();
        let mut trustworthy_validators: Vec<u32> = Vec::new();
        let mut trustworthy_all: u32 = 0;
        for index in 0..validators.len() {
            let value = credibility.get(index).unwrap();
            if value >= self.evaluation.threshold.min_seleted_threshold {
                let high = sum + value;
                let select = Selector {
                    low: sum,
                    high: high,
                    selected: false,
                    pk: validators.get(index).unwrap(),
                };
                sum = high;
                selector.push(select);
                trustworthy_validators.push(value);
            }
        }

        if selector.len() <= self.evaluation.selected_number as usize {
            let selected_validators: Vec<PublicKey> =
                selector.into_iter().map(|select| select.pk).collect();
            self.evaluation.current_validators = selected_validators;
        } else {
            // probability of being selected
            // let mut probability_seleted: Vec<(PublicKey, u32)> = Vec::new();
            for value in trustworthy_validators.into_iter() {
                let probability = PRECISION * value / sum;
                if value >= self.evaluation.threshold.trustworthy_threshold {
                    trustworthy_all += probability;
                }
            }
            let total_num = self.evaluation.selected_number as u32;
            let credibility_selected_num = (total_num
                * std::cmp::max(
                    std::cmp::min(
                        trustworthy_all,
                        self.evaluation.credibility_selection_ratio.upper_limit,
                    ),
                    self.evaluation.credibility_selection_ratio.lower_limit,
                )
                / PRECISION) as usize;
            let mut selection_validators: HashSet<PublicKey> = HashSet::new();
            let mut random = env::random_seed();
            self.internal_credibility_selection(
                random.clone(),
                &mut selector,
                &sum,
                credibility_selected_num,
                &mut selection_validators,
            );

            random = env::sha256(&random);
            self.internal_random_selection(
                random,
                &mut selector,
                &(total_num as usize),
                &mut selection_validators,
            );
            self.evaluation.current_validators =
                selection_validators.into_iter().map(|pk| pk).collect();
        }
    }

    fn register_validator(&mut self, validator: PublicKey) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        // let pk = &env::signer_account_pk();
        match self.evaluation.validators_credibility.get(&validator) {
            None => {
                self.evaluation
                    .validators_credibility
                    .insert(&validator, &self.evaluation.initial_credibility_value);
            }
            _ => assert!(false, "already registered"),
        };
    }

    fn unregister_validator(&mut self, validator: PublicKey) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.validators_credibility.remove(&validator);
        for i in 0..self.evaluation.current_validators.len() {
            if validator == self.evaluation.current_validators[i] {
                self.evaluation.current_validators.remove(i);
                return;
            }
        }
    }

    fn get_validators(&self, validators: Option<Vec<PublicKey>>) -> Vec<(PublicKey, u32)> {
        // let mut current_node_credibility: Vec<ValidatorCredibility> = Vec::new();
        if validators.is_none() {
            self.evaluation
                .validators_credibility
                .iter()
                .map(|(validator, credibility_value)| (validator, credibility_value))
                .collect()
        } else {
            validators
                .unwrap()
                .into_iter()
                .map(|validator| {
                    (
                        validator.clone(),
                        self.evaluation
                            .validators_credibility
                            .get(&validator)
                            .unwrap_or(0),
                    )
                })
                .collect()
        }
    }
}

// For Debug
#[near_bindgen]
impl CrossChain {
    //for debug
    pub fn register_validators(&mut self, validators: Vec<PublicKey>, credibility: u32) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        // let pk = &env::signer_account_pk();
        for validator in validators {
            self.evaluation
                .validators_credibility
                .insert(&validator, &credibility);
        }
    }

    pub fn clear_validators(&mut self) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.evaluation.current_validators.clear();
        self.evaluation.validators_credibility.clear();
    }

    pub fn rm_sent_message(&mut self, to_chain: String, id: u64) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        let key = MessageKey {
            chain: to_chain.clone(),
            id,
        };
        if self.sent_message.contains_key(&key) {
            self.sent_message.remove(&key);
            let count = self.sent_message_count.get(&to_chain).unwrap() - 1;
            self.sent_message_count.insert(&to_chain, &count);
        }
    }

    pub fn clear_sent_message(&mut self, chains: Vec<String>) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        for chain_name in chains {
            for id in 1..self
                .sent_message_count
                .get(&chain_name.to_string())
                .unwrap_or(0)
                + 1
            {
                let key = MessageKey {
                    chain: chain_name.to_string(),
                    id,
                };
                if self.sent_message.contains_key(&key) {
                    self.sent_message.remove(&key);
                }
            }
            self.sent_message_count.remove(&chain_name.to_string());
        }
    }

    pub fn clear_received_message(&mut self, chains: Vec<String>) {
        assert_eq!(env::predecessor_account_id(), self.owner, "Unauthorized");
        self.executable_message.clear();
        self.pending_message.clear();
        let validators: Vec<PublicKey> = self
            .evaluation
            .validators_credibility
            .iter()
            .map(|(validator, _)| validator)
            .collect();
        for chain_name in chains {
            for validator in validators.clone() {
                log!("chain_name: {}", chain_name.to_string());
                self.final_received_message_id.remove(&CountKey {
                    chain: chain_name.to_string(),
                    pk: validator,
                });
            }
            self.latest_message_id.remove(&chain_name.to_string());
        }
    }
}
