use crate::cross_impl::{CrossChain, PRECISION};
use crate::evaluation::EvaluationCoefficient;
use near_sdk::PublicKey;

// const MAX_WEIGHT: u32 = 10_000;

impl CrossChain {
    pub fn new_default_coefficient() -> EvaluationCoefficient {
        EvaluationCoefficient {
            min_credibility: 0,
            max_credibility: 10_000,
            middle_credibility: (10_000 - 0) / 2,
            range_crediblility: 10_000 - 0,
            success_step: 100,
            do_evil_step: 200,
            exception_step: 100,
        }
    }

    pub fn update_validator_credibility(
        &mut self,
        trusted: Vec<PublicKey>,
        untrusted: Vec<PublicKey>,
        exeception: Vec<(Vec<PublicKey>, u32)>,
    ) {
        // assert_eq!(
        //     env::predecessor_account_id(),
        //     self.vc_contract_id,
        //     "EVALUATION: Only call by vc contract"
        // );
        let mut credibility_value: u32;
        let coefficient = self.evaluation.evaluation_coefficient.clone();
        // update current trusted validators credibility
        for validator in trusted {
            let origin_node_credibility = self
                .evaluation
                .validators_credibility
                .get(&validator)
                .unwrap_or(0);
            if self
                .evaluation
                .validators_credibility
                .get(&validator)
                .unwrap_or(0)
                < coefficient.middle_credibility
            {
                credibility_value = coefficient.success_step
                    * (origin_node_credibility - coefficient.min_credibility)
                    / coefficient.range_crediblility
                    + origin_node_credibility;
            } else {
                credibility_value = coefficient.success_step
                    * (coefficient.max_credibility - origin_node_credibility)
                    / coefficient.range_crediblility
                    + origin_node_credibility;
            }
            self.update_storage_date(validator, credibility_value);
        }

        // update current untrusted validators credibility
        for validator in untrusted {
            let origin_node_credibility = self
                .evaluation
                .validators_credibility
                .get(&validator)
                .unwrap_or(0);
            credibility_value = origin_node_credibility
                - coefficient.do_evil_step
                    * (origin_node_credibility - coefficient.min_credibility)
                    / coefficient.range_crediblility;
            self.update_storage_date(validator, credibility_value);
        }
        // update current exeception validators credibility
        for (validators, credibility_weight) in exeception {
            for validator in validators {
                let origin_node_credibility = self
                    .evaluation
                    .validators_credibility
                    .get(&validator)
                    .unwrap_or(0);
                credibility_value = origin_node_credibility
                    - coefficient.exception_step
                        * (origin_node_credibility - coefficient.min_credibility)
                        / coefficient.range_crediblility
                        * (PRECISION - credibility_weight)
                        / PRECISION;
                self.update_storage_date(validator, credibility_value);
            }
        }
    }

    fn update_storage_date(&mut self, pk: PublicKey, value: u32) {
        self.evaluation.validators_credibility.insert(&pk, &value);
    }
}
