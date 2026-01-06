# DollarDream - Solana Jackpot Protocol
## Implementation Plan of Action

---

## Phase 1: Core Smart Contract Development (COMPLETED)

### 1.1 Project Setup
- [x] Create Anchor project structure
- [x] Configure Cargo.toml with dependencies
- [x] Set up Anchor.toml configuration

### 1.2 Account Structures
- [x] `JackpotState` - Global protocol state
- [x] `UserInfo` - Per-user ticket tracking
- [x] `LpInfo` - Per-LP deposit and stake tracking
- [x] `ReferrerInfo` - Referral fee tracking
- [x] `RoundHistory` - Historical round data

### 1.3 Core Instructions
- [x] `initialize` - Protocol initialization
- [x] `purchase_tickets` - Ticket purchasing with fee distribution
- [x] `lp_deposit` - LP capital deposits
- [x] `lp_adjust_risk` - Risk percentage adjustment
- [x] `lp_withdraw` - Two-step withdrawal process
- [x] `request_randomness` - VRF request
- [x] `fulfill_randomness` - VRF callback and winner selection
- [x] `claim_winnings` - Jackpot claim
- [x] `claim_lp_fees` - LP fee claim
- [x] `claim_referrer_fees` - Referrer fee claim

### 1.4 Admin Instructions
- [x] `update_config` - Protocol parameter updates
- [x] `transfer_authority` - Authority transfer
- [x] `pause/unpause` - Emergency controls

### 1.5 Security
- [x] Safe math utilities (overflow/underflow protection)
- [x] Comprehensive error codes
- [x] Account validation constraints
- [x] PDA security with bump seeds

---

## Phase 2: Testing & Auditing (IN PROGRESS)

### 2.1 Unit Tests
- [ ] Test all success paths for each instruction
- [ ] Test all error conditions
- [ ] Test boundary conditions (max values, zero values)
- [ ] Test state transitions

### 2.2 Integration Tests
- [ ] Full round lifecycle test
- [ ] Multiple users purchasing tickets
- [ ] Multiple LPs with different risk levels
- [ ] Referral system tests
- [ ] Edge cases (no tickets, no LPs, etc.)

### 2.3 Security Tests
- [ ] Unauthorized access attempts
- [ ] Integer overflow/underflow attempts
- [ ] Account substitution attacks
- [ ] Reentrancy attempts

### 2.4 Fuzzing
- [ ] Set up Trdelnik fuzzing
- [ ] Run minimum 100,000 fuzzing iterations
- [ ] Address any issues found

### 2.5 Audit Preparation
- [ ] Code documentation
- [ ] Security checklist review
- [ ] External audit engagement

---

## Phase 3: VRF Integration

### 3.1 Choose VRF Provider
Options:
1. **ORAO VRF** (Recommended) - Simpler integration, faster callbacks
2. **Switchboard VRF** - Most established, more complex
3. **Pyth Entropy** - Commit-reveal protocol

### 3.2 Implementation Steps
- [ ] Add VRF provider SDK dependency
- [ ] Implement VRF account setup
- [ ] Implement request_randomness CPI call
- [ ] Implement fulfill_randomness callback handling
- [ ] Test VRF integration on devnet

---

## Phase 4: Backend Services

### 4.1 Crank Service
Build automated service to:
- [ ] Monitor round end times
- [ ] Call `request_randomness` when round ends
- [ ] Handle VRF callbacks
- [ ] Distribute winnings/fees after settlement

### 4.2 Indexer Service
- [ ] Index all protocol events
- [ ] Track user ticket purchases
- [ ] Track LP positions
- [ ] Track round history
- [ ] API endpoints for frontend

### 4.3 Monitoring & Alerting
- [ ] Set up protocol monitoring
- [ ] Alert on unusual activity
- [ ] Track TVL, ticket volume, LP returns

---

## Phase 5: Frontend Development

### 5.1 User Interface
- [ ] Ticket purchase flow
- [ ] Wallet connection (Phantom, Solflare, etc.)
- [ ] Real-time jackpot display
- [ ] Round countdown timer
- [ ] Win probability calculator
- [ ] Transaction history

### 5.2 LP Dashboard
- [ ] Deposit/withdraw interface
- [ ] Risk adjustment controls
- [ ] Fee earnings display
- [ ] Historical returns

### 5.3 Referral System
- [ ] Referral link generation
- [ ] Referral tracking dashboard
- [ ] Fee claim interface

---

## Phase 6: Devnet Deployment

### 6.1 Deployment Steps
```bash
# Build program
anchor build --verifiable

# Deploy to devnet
solana config set --url devnet
anchor deploy

# Initialize protocol
# (Use TypeScript script)
```

### 6.2 Testing Checklist
- [ ] Initialize protocol with test USDC
- [ ] Test LP deposits
- [ ] Test ticket purchases
- [ ] Test full round with VRF
- [ ] Test claims
- [ ] Test admin functions
- [ ] Run for 2+ weeks with real usage patterns

---

## Phase 7: Mainnet Launch

### 7.1 Pre-Launch Checklist
- [ ] Security audit completed
- [ ] All audit findings addressed
- [ ] Devnet testing complete
- [ ] Verifiable build confirmed
- [ ] Monitoring systems ready
- [ ] Emergency procedures documented

### 7.2 Launch Steps
```bash
# Build verifiable
anchor build --verifiable

# Deploy to mainnet
solana config set --url mainnet-beta
anchor deploy

# Verify deployment
anchor verify <PROGRAM_ID>
```

### 7.3 Post-Launch
- [ ] Initialize with real USDC mint
- [ ] Seed initial LP pool
- [ ] Enable public access
- [ ] Monitor first rounds closely
- [ ] Marketing launch

---

## Key Configuration Parameters

| Parameter | Default | Description |
|-----------|---------|-------------|
| `ticket_price` | 1 USDC | Cost per ticket |
| `lp_fee_bps` | 2000 (20%) | LP fee on ticket sales |
| `referrer_fee_bps` | 1000 (10%) | Referrer fee on ticket sales |
| `round_duration` | 86400 (24h) | Time between drawings |
| `max_lp_count` | 100 | Maximum number of LPs |
| `lp_pool_cap` | 1M USDC | Maximum LP pool size |
| `min_lp_deposit` | 250 USDC | Minimum LP deposit |

---

## Security Considerations

### Critical Points
1. **VRF Security**: Never use blockhash alone for randomness
2. **Integer Safety**: Always use checked arithmetic
3. **Account Validation**: Verify all account constraints
4. **Access Control**: Validate signers for all operations
5. **State Consistency**: Update state before external calls

### Emergency Procedures
1. **Pause Protocol**: Admin can pause all operations
2. **Authority Transfer**: Two-step process for safety
3. **LP Withdrawal**: Two-step process protects against mid-round exits

---

## File Structure

```
DollarDream/
├── Anchor.toml
├── Cargo.toml
├── package.json
├── tsconfig.json
├── PLAN_OF_ACTION.md
├── programs/
│   └── dollar_dream/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── errors.rs
│           ├── state/
│           │   ├── mod.rs
│           │   ├── jackpot_state.rs
│           │   ├── user_info.rs
│           │   ├── lp_info.rs
│           │   ├── referrer_info.rs
│           │   └── round_history.rs
│           ├── instructions/
│           │   ├── mod.rs
│           │   ├── initialize.rs
│           │   ├── purchase_tickets.rs
│           │   ├── lp_deposit.rs
│           │   ├── lp_adjust_risk.rs
│           │   ├── lp_withdraw.rs
│           │   ├── request_randomness.rs
│           │   ├── fulfill_randomness.rs
│           │   ├── claim_winnings.rs
│           │   ├── claim_lp_fees.rs
│           │   ├── claim_referrer_fees.rs
│           │   ├── update_config.rs
│           │   └── pause.rs
│           └── utils/
│               ├── mod.rs
│               └── safe_math.rs
├── tests/
│   └── dollar_dream.ts
└── app/
    └── sdk.ts
```

---

## Next Steps

1. **Install Dependencies**
   ```bash
   cd DollarDream
   yarn install
   ```

2. **Build Program**
   ```bash
   anchor build
   ```

3. **Run Tests**
   ```bash
   anchor test
   ```

4. **Deploy to Devnet**
   ```bash
   solana config set --url devnet
   anchor deploy
   ```
