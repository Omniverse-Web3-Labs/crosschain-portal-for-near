/*
 * @Description:
 * @Author: kay
 * @Date: 2022-03-15 16:01:48
 * @LastEditTime: 2022-07-01 11:22:03
 * @LastEditors: kay
 */

// use cross_chain::Message;
use cross_chain::evaluation::{CredibilitySelectionRatio, EvaluationCoefficient, Threshold};
use near_sdk::serde_json::json;
use near_sdk::{AccountId, PublicKey};
use near_sdk_sim::{init_simulator, to_yocto, UserAccount, DEFAULT_GAS};
use protocol_sdk::{Content, Message, Payload, Session, Value};
use std::str::FromStr;

near_sdk_sim::lazy_static_include::lazy_static_include_bytes! {
  CC_WASM_BYTES => "res/cross_chain.wasm",
}
const CC_ID: &str = "cc";

// pub fn create_message()
pub fn create_message() -> (Message, Message) {
    let mut payload = Payload::new();
    payload.push_item(
        "account_id".to_string(),
        Value::String("shanks.testnet".to_string()),
    );
    let message_1: Message = Message {
        from_chain: "OTHER_CHAIN".to_string(),
        to_chain: "NEAR_CHAIN".to_string(),
        sender: "OTHER_CHAIN_LOCKER".to_string(),
        signer: "OTHER_CHAIN_CALLER".to_string(),
        sqos: Vec::new(),
        content: Content {
            contract: "ft.shanks.testnet".to_string(),
            action: "ft_balance_of".to_string(),
            data: payload.to_bytes(),
        }, // content: "alice".to_string(),
        session: Session {
            id: 0,
            callback: None,
        },
    };

    let mut payload = Payload::new();
    payload.push_item(
        "account_id".to_string(),
        Value::String("other_account".to_string()),
    );
    let message_2: Message = Message {
        from_chain: "OTHER_CHAIN".to_string(),
        to_chain: "NEAR_CHAIN".to_string(),
        sender: "OTHER_CHAIN_LOCKER".to_string(),
        signer: "OTHER_CHAIN_CALLER".to_string(),
        sqos: Vec::new(),
        content: Content {
            contract: "ft_shanks.testnet".to_string(),
            action: "ft_balance_of".to_string(),
            data: payload.to_bytes(),
        }, // content: "alice".to_string(),
        session: Session {
            id: 0,
            callback: None,
        },
    };
    (message_1, message_2)
}

pub fn init_no_macros(
    credibility_weight_threshold: u32,
    initial_credibility_value: u32,
    trustworthy_threshold: u32,
    selected_number: Option<u32>,
) -> (UserAccount, UserAccount) {
    let threshold = Threshold {
        min_seleted_threshold: 3500,
        credibility_weight_threshold,
        trustworthy_threshold,
    };
    let evaluation_coefficient = EvaluationCoefficient {
        min_credibility: 0,
        max_credibility: 10_000,
        middle_credibility: (10_000 - 0) / 2,
        range_crediblility: 10_000 - 0,
        success_step: 100,
        do_evil_step: 200,
        exception_step: 100,
    };

    let credibility_selection_ratio = CredibilitySelectionRatio {
        upper_limit: 8000,
        lower_limit: 5000,
    };

    let root = init_simulator(None);
    let cc = root.deploy(&CC_WASM_BYTES, CC_ID.parse().unwrap(), to_yocto("2000"));
    cc.call(
        CC_ID.parse().unwrap(),
        "new",
        &json!({
          "owner": root.account_id(),
          "initial_credibility_value": initial_credibility_value,
          "threshold": threshold,
          "evaluation_coefficient": evaluation_coefficient,
          "credibility_selection_ratio": credibility_selection_ratio,
          "selected_number": selected_number.unwrap_or(13),
        })
        .to_string()
        .into_bytes(),
        DEFAULT_GAS / 2,
        0,
    )
    .assert_success();
    (root, cc)
}

pub fn register_validators(
    creater: &UserAccount,
    account_num: u32,
) -> (Vec<UserAccount>, Vec<PublicKey>) {
    let mut validators: Vec<UserAccount> = Vec::new();
    let mut validators_pk: Vec<PublicKey> = Vec::new();
    for num in 1..=account_num {
        let account_str = format!("validator{}", num);
        let validator = creater.create_user(AccountId::new_unchecked(account_str), to_yocto("10"));
        let pk = format!("{}", validator.signer.public_key);
        creater
            .call(
                CC_ID.parse::<AccountId>().unwrap(),
                "register_validator",
                &json!({ "validator": pk }).to_string().into_bytes(),
                near_sdk_sim::DEFAULT_GAS / 2,
                0,
            )
            .assert_success();
        validators.push(validator);
        validators_pk.push(PublicKey::from_str(&pk).unwrap());
    }
    (validators, validators_pk)
}

pub fn call_receive_message(messages: Vec<(&[UserAccount], &Message)>) {
    let id: u32 = 1;
    for (validators, message) in messages {
        for validator in validators {
            let outcome = validator.call(
                CC_ID.parse().unwrap(),
                "receive_message",
                &json!({"id": id, 
                        "message": message})
                .to_string()
                .into_bytes(),
                DEFAULT_GAS,
                0,
            );
            // .assert_success();
            outcome.assert_success();
            // println!("{:?}", outcome.promise_results());
        }
    }
}
