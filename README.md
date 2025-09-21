# crosschain portal for NEAR
Smart contracts that provide some of the basic functions of the cross chain service for NEAR.

## Accounts

### Test

cross contract: `d-hub.testnet`, receive message from other chains

locker contract: `locker.shanks.testnet`, business logic contract

verification contract: `vc.d-hub.testnet`, contract of verify message

evaluation contract: `ec.d-hub.testnet`, contract of reload validator

validator: `georgecross.testnet`, carry message from other chains

## Actions

```sh
near call d-hub.testnet new '{"owner": "d-hub.testnet", "verification_contract": "vc.d-hub.testnet", "evaluation_contract": "ec.d-hub.testnet"}' --accountId d-hub.testnet
```

### register locker

```sh
near call d-hub.testnet register '' --accountId locker.testnet
```

### add validator

```sh
near call d-hub.testnet reload_validators '{"validators": "ed25519:Hr61mCNpgBxuCNJNAH82A6fKhsXsSsUB8zp1m2VYTars"}' --accountId ec.d-hub.testnet
```

### validators receive cross chain message

```sh
near call d-hub.testnet receive_message '{"id": 1, "from_chain": "BSC Test", "to_chain": "NEAR", "sender": "lat1ysqyczq7la04csd6tadfe6tt7kc9egmd3w2tpd", "content": {"contract": "locker.shanks.testnet", "action": "receive", "data": "{\"receiver\":\"locker.testnet\",\"amount\":\"1\"}"}}' --accountId georgecross.testnet
```

### execute received message

```sh
near call d-hub.testnet execute_message '{"from_chain": "BSC Test", "id": 1}' --accountId georgecross.testnet --gas 65000000000000
```

### get validator final received id

```sh
near view d-hub.testnet get_final_received_message_id '{"from_chain": "BSC Test", "validator": "ed25519:Hr61mCNpgBxuCNJNAH82A6fKhsXsSsUB8zp1m2VYTars"}'
```

### get chain lastest receive id

```sh
near view d-hub.testnet get_latest_message_id '{"from_chain": "BSC Test"}'
```

## get executable messages

```sh
near view d-hub.testnet get_executable_message '{"from_index": 0, "limit": 10}'
```

### get pendding messages

```sh
near view d-hub.testnet get_pending_message '{"from_chain":"BSC Test", "id": 1}'
```

### get next receive message id

```sh
near view d-hub.testnet get_msg_porting_task '{"from_chain": "BSC Test", "validator": "ed25519:Hr61mCNpgBxuCNJNAH82A6fKhsXsSsUB8zp1m2VYTars"}'
```

## User

For User, transfer `SKS` token, created by ft.shanks.testnet, from NEAR to BSC

```sh
near call ft.shanks.testnet ft_transfer_call '{"receiver_id": "locker.shanks.testnet", "amount": "1000000000000000000", "memo": "transfer to BSC", "msg": "{\"receiver\":\"lat1u8ef0r4hsr8xn7maxe7as0qtn0tx4mscgjfxgw\",\"to_chain\":\"BSC Test\"}"}' --accountId shanks.testnet --amount 0.000000000000000000000001 --gas 65000000000000
```
