/*
 * @Description:
 * @Author: kay
 * @Date: 2022-03-15 16:28:56
 * @LastEditTime: 2022-07-01 11:28:54
 * @LastEditors: kay
 */

use crate::utils::{
    call_receive_message, create_message, init_no_macros as init, register_validators,
};
// use cross_chain::{Message, MessageKey};
// use protocol_sdk::evaluation::ValidatorCredibility;
use cross_chain::MessageKey;
use near_sdk::serde_json::json;
use near_sdk::PublicKey;
use near_sdk_sim::DEFAULT_GAS;
use protocol_sdk::Message;

#[test]
pub fn simulate_select_validator() {
    let initail_credibiltiy_value: u32 = 4000;
    let credibility_weight_threshold: u32 = 4000;
    let trustworthy_threshold: u32 = 3500;
    // defalue select 13 validators
    let (root, cc) = init(
        credibility_weight_threshold,
        initail_credibiltiy_value,
        trustworthy_threshold,
        None,
    );
    let (_, validators) = register_validators(&root, 50);
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0);
    let reture_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators }).to_string().into_bytes(),
        )
        .unwrap_json();
    assert_eq!(reture_value.len(), 50);
    // print!("All validators:\n");
    // for (pk, value) in reture_value {
    //     println!("[{}, {}]", serde_json::to_string(&pk).unwrap(), value);
    // }

    let reture_value: Vec<PublicKey> = cc
        .view(cc.account_id(), "get_current_validators", b"")
        .unwrap_json();
    assert_eq!(reture_value.len(), 13);
    // print!("Selected validators:\n");
    // for pk in reture_value {
    //     println!("{}", serde_json::to_string(&pk).unwrap());
    // }

    root.call(
        cc.account_id(),
        "set_selected_number",
        &json!({ "number": 3 }).to_string().into_bytes(),
        near_sdk_sim::DEFAULT_GAS / 2,
        0,
    )
    .assert_success();
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0)
        .assert_success();
    let reture_value: Vec<PublicKey> = cc
        .view(cc.account_id(), "get_current_validators", b"")
        .unwrap_json();

    assert_eq!(reture_value.len(), 3);
    // print!("Selected validators:\n");
    // for pk in reture_value {
    //     println!("{}", serde_json::to_string(&pk).unwrap());
    // }
}

#[test]
pub fn simulate_receive_message() {
    let initail_credibiltiy_value: u32 = 4000;
    let credibility_weight_threshold: u32 = 4000;
    let trustworthy_threshold: u32 = 3500;
    let (root, cc) = init(
        credibility_weight_threshold,
        initail_credibiltiy_value,
        trustworthy_threshold,
        None,
    );
    let (validators, _) = register_validators(&root, 1);
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0);
    let (message_1, _) = create_message();

    let received_message = vec![(&validators[..], &message_1)];
    call_receive_message(received_message);
    let return_value: Vec<(MessageKey, Message)> = cc
        .view(
            cc.account_id(),
            "get_executable_message",
            &json!({"from_index": 0u32, "limit": 10u32})
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    // println!("executable message: {:?}", return_value);
    assert_eq!(return_value[0].1, message_1);
    let outcome = root.call(
        cc.account_id(),
        "execute_message",
        &json!({"from_chain": return_value[0].0.chain,
                "id": return_value[0].0.id})
        .to_string()
        .into_bytes(),
        DEFAULT_GAS,
        0,
    );
    outcome.assert_success();
    // println!("{:?}", outcome.promise_results());
}

// test credibility < middle
#[test]
pub fn simulate_validator_crediblity_greater_middle_crediblity() {
    let initail_credibiltiy_value: u32 = 4800u32;
    let credibility_weight_threshold: u32 = 1000u32;
    let trustworthy_threshold: u32 = 3500;
    let (root, cc) = init(
        credibility_weight_threshold,
        initail_credibiltiy_value,
        trustworthy_threshold,
        None,
    );
    let (validators, validators_pk) = register_validators(&root, 10);
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0);
    let (message_1, _) = create_message();
    let received_message = vec![(&validators[..], &message_1)];
    call_receive_message(received_message);
    let return_value: Vec<(MessageKey, Message)> = cc
        .view(
            cc.account_id(),
            "get_executable_message",
            &json!({"from_index": 0u32, "limit": 1u32})
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    assert_eq!(message_1, return_value[0].1);
    // check credibility value
    let credibility_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators_pk })
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    let expect_value: u32 = 100 * initail_credibiltiy_value / 10000 + initail_credibiltiy_value;
    for (_, value) in credibility_value {
        assert_eq!(expect_value, value);
    }
}

// test credibility >= middle
#[test]
pub fn simulate_credibility_eq_or_greater_than_middle() {
    let initail_credibiltiy_value: u32 = 6000u32;
    let credibility_weight_threshold: u32 = 1000u32;
    let trustworthy_threshold: u32 = 3500;
    let (root, cc) = init(
        credibility_weight_threshold,
        initail_credibiltiy_value,
        trustworthy_threshold,
        None,
    );
    let (validators, validators_pk) = register_validators(&root, 10);
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0);
    let (message_1, _) = create_message();
    let received_message = vec![(&validators[..], &message_1)];
    call_receive_message(received_message);

    let return_value: Vec<(MessageKey, Message)> = cc
        .view(
            cc.account_id(),
            "get_executable_message",
            &json!({"from_index": 0u32, "limit": 1u32})
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    assert_eq!(message_1, return_value[0].1);
    // check credibility value
    let credibility_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators_pk })
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    let expect_value: u32 =
        100 * (10000 - initail_credibiltiy_value) / 10000 + initail_credibiltiy_value;
    for (_, value) in credibility_value {
        assert_eq!(expect_value, value);
    }
}

// test with untrusted node
#[test]
pub fn simulate_with_untrusted() {
    let initail_credibiltiy_value: u32 = 6000u32;
    let credibility_weight_threshold: u32 = 1000u32;
    let trustworthy_threshold: u32 = 3500;
    let (root, cc) = init(
        credibility_weight_threshold,
        initail_credibiltiy_value,
        trustworthy_threshold,
        None,
    );
    let (validators, validators_pk) = register_validators(&root, 9);
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0);
    let (message_1, message_2) = create_message();
    let received_message = vec![
        (&validators[..5], &message_1),
        (&validators[5..], &message_2),
    ];
    call_receive_message(received_message);

    let return_value: Vec<(MessageKey, Message)> = cc
        .view(
            cc.account_id(),
            "get_executable_message",
            &json!({"from_index": 0u32, "limit": 20u32})
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    assert_eq!(message_1, return_value[0].1);
    // assert_ne!(message_2, return_value[0].1);
    // check credibility value
    let trusted_credibility_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators_pk[..5].to_vec() })
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    let expect_trusted_value: u32 =
        100 * (10000 - initail_credibiltiy_value) / 10000 + initail_credibiltiy_value;
    for (_, value) in trusted_credibility_value {
        assert_eq!(expect_trusted_value, value);
    }

    let untrusted_credibility_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators_pk[5..].to_vec() })
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    let expect_untrusted_value: u32 =
        initail_credibiltiy_value - 200 * initail_credibiltiy_value / 10000;
    for (_, value) in untrusted_credibility_value {
        assert_eq!(expect_untrusted_value, value);
    }
}

// test with inconsistency
#[test]
pub fn simulate_with_inconsistency() {
    let initail_credibiltiy_value: u32 = 6000u32;
    let credibility_weight_threshold: u32 = 6000u32;
    let trustworthy_threshold: u32 = 3500;
    let (root, cc) = init(
        credibility_weight_threshold,
        initail_credibiltiy_value,
        trustworthy_threshold,
        None,
    );
    let (validators, validators_pk) = register_validators(&root, 9);
    root.call(cc.account_id(), "select_validators", b"", DEFAULT_GAS, 0);
    let (message_1, message_2) = create_message();
    let exception_verify_message1 = (&validators[..5], &message_1);
    let exception_verify_message2 = (&validators[5..], &message_2);
    let received_message = vec![exception_verify_message1, exception_verify_message2];
    call_receive_message(received_message);

    let return_value: Vec<(MessageKey, Message)> = cc
        .view(
            cc.account_id(),
            "get_executable_message",
            &json!({"from_index": 0u32, "limit": 1u32})
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    assert_eq!(return_value, Vec::new());

    let exception_total_credibility = initail_credibiltiy_value * validators_pk.len() as u32;
    let exception_total_credibility1 =
        initail_credibiltiy_value * exception_verify_message1.0.len() as u32;
    let exception_credibility_weight1 =
        10000 * exception_total_credibility1 / exception_total_credibility;

    let exception_total_credibility2 =
        initail_credibiltiy_value * exception_verify_message2.0.len() as u32;
    let exception_credibility_weight2 =
        10000 * exception_total_credibility2 / exception_total_credibility;

    let exception_credibility1_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators_pk[..5] })
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    let expect_exception_credibity1: u32 = initail_credibiltiy_value
        - 100 * (initail_credibiltiy_value) / 10000 * (10000 - exception_credibility_weight1)
            / 10000;
    for (_, value) in exception_credibility1_value {
        assert_eq!(expect_exception_credibity1, value);
    }

    let exception_credibility2_value: Vec<(PublicKey, u32)> = cc
        .view(
            cc.account_id(),
            "get_validators",
            &json!({ "validators": validators_pk[5..] })
                .to_string()
                .into_bytes(),
        )
        .unwrap_json();
    let expect_exception_credibity2: u32 = initail_credibiltiy_value
        - 100 * (initail_credibiltiy_value) / 10000 * (10000 - exception_credibility_weight2)
            / 10000;
    for (_, value) in exception_credibility2_value {
        assert_eq!(expect_exception_credibity2, value);
    }
}
