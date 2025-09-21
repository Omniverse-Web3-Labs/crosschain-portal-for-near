/*
 * @Description:
 * @Author: kay
 * @Date: 2022-03-18 14:38:13
 * @LastEditTime: 2022-06-27 15:46:14
 * @LastEditors: kay
 */

use crate::cross_impl::CrossChain;
use crate::cross_impl::GroupCredibility;
use crate::cross_impl::MessageKey;
use near_sdk::PublicKey;

impl CrossChain {
    pub fn msg_verify(
        &mut self,
        key: &MessageKey,
        total_credibility: u64,
    ) -> (Vec<PublicKey>, Vec<PublicKey>, Vec<(Vec<PublicKey>, u32)>) {
        //   log!(
        //     "The number of validators: {}",
        //     self.evaluation.current_validators.len()
        // );
        let mut aggregation: Vec<GroupCredibility> = self
            .pending_message
            .get(&key)
            .unwrap()
            .into_iter()
            .map(|(_, value)| {
                let mut return_value = value.clone();
                return_value.credibility_weight =
                    (value.group_credibility_value * 10000 / total_credibility) as u32;
                return_value
            })
            .collect();
        aggregation.sort_by(|a, b| b.credibility_weight.cmp(&a.credibility_weight));

        let mut trusted: Vec<PublicKey> = Vec::new();
        let mut untrusted: Vec<PublicKey> = Vec::new();
        let mut exeception: Vec<(Vec<PublicKey>, u32)> = Vec::new();
        // log!(
        //     "credibility_weight: {}, credibility_weight_threshold: {}",
        //     aggregation[0].credibility_weight,
        //     self.evaluation.threshold.credibility_weight_threshold
        // );
        if aggregation[0].credibility_weight
            >= self.evaluation.threshold.credibility_weight_threshold
        {
            self.executable_message
                .insert(&key, &aggregation[0].message);
            trusted = aggregation.remove(0).validators;
            for group in aggregation {
                untrusted.extend(group.validators);
            }
        } else {
            for group in aggregation {
                exeception.push((group.validators, group.credibility_weight));
            }
        }
        (trusted, untrusted, exeception)
    }
}
