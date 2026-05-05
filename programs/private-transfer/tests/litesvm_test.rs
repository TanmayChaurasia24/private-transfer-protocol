use anchor_lang::{InstructionData, ToAccountMetas};
use litesvm::LiteSVM;
use solana_sdk::{
    instruction::Instruction,
    pubkey::Pubkey,
    signature::{Keypair, Signer},
    system_program,
    transaction::Transaction,
};

fn setup() -> (LiteSVM, Keypair, Keypair) {
    let mut svm = LiteSVM::new();

    let admin = Keypair::new();
    let user = Keypair::new();

    svm.airdrop(&admin.pubkey(), 10_000_000_000).unwrap();
    svm.airdrop(&user.pubkey(), 10_000_000_000).unwrap();

    let program_id = private_transfer::ID;
    let program_so = "../../target/deploy/private_transfer.so";
    svm.add_program_from_file(program_id, program_so)
        .expect("Failed to load program .so — run `anchor build` first");

   (svm, admin, user)
}

fn config_pda() -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"config"], &private_transfer::ID)
}

fn user_registry_pda(user: &Pubkey) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"user_registry", user.as_ref()], &private_transfer::ID)
}

fn send_tx(svm: &mut LiteSVM, ixs: &[Instruction], payer: &Keypair, signers: &[&Keypair]) {
    let blockhash = svm.latest_blockhash();
    let tx = Transaction::new_signed_with_payer(ixs, Some(&payer.pubkey()), signers, blockhash);
    svm.send_transaction(tx).expect("Transaction failed");
}

fn send_tx_expect_err(
    svm: &mut LiteSVM,
    ixs: &[Instruction],
    payer: &Keypair,
    signers: &[&Keypair],
) {
    let blockhash = svm.latest_blockhash();
    let tx = Transaction::new_signed_with_payer(ixs, Some(&payer.pubkey()), signers, blockhash);
    assert!(
        svm.send_transaction(tx).is_err(),
        "Expected transaction to fail, but it succeeded"
    );
}

fn initialize_ix(admin: &Pubkey, fee_bps: u16, transfer_cap: u64) -> Instruction {
    let (config, _) = config_pda();
    Instruction {
        program_id: private_transfer::ID,
        accounts: private_transfer::accounts::Initialize {
            admin: *admin,
            config,
            system_program: system_program::id(),
        }
        .to_account_metas(None),
        data: private_transfer::instruction::Initialize {
            fee_bps,
            transfer_cap,
        }
        .data(),
    }
}

fn register_user_ix(user: &Pubkey) -> Instruction {
    let (config, _) = config_pda();
    let (user_registry, _) = user_registry_pda(user);
    Instruction {
        program_id: private_transfer::ID,
        accounts: private_transfer::accounts::RegisterUser {
            user: *user,
            config,
            user_registry,
            system_program: system_program::id(),
        }
        .to_account_metas(None),
        data: private_transfer::instruction::RegisterUser {}.data(),
    }
}

fn update_config_ix(
    admin: &Pubkey,
    new_fee_bps: Option<u16>,
    new_transfer_cap: Option<u64>,
    new_paused: Option<bool>,
) -> Instruction {
    let (config, _) = config_pda();
    Instruction {
        program_id: private_transfer::ID,
        accounts: private_transfer::accounts::UpdateConfig {
            admin: *admin,
            config,
        }
        .to_account_metas(None),
        data: private_transfer::instruction::UpdateConfig {
            new_fee_bps,
            new_transfer_cap,
            new_paused,
        }
        .data(),
    }
}

fn deactivate_user_ix(admin: &Pubkey, user_registry: &Pubkey) -> Instruction {
    let (config, _) = config_pda();
    Instruction {
        program_id: private_transfer::ID,
        accounts: private_transfer::accounts::AdminUserAction {
            admin: *admin,
            config,
            user_registry: *user_registry,
        }
        .to_account_metas(None),
        data: private_transfer::instruction::DeactivateUser {}.data(),
    }
}

fn reactivate_user_ix(admin: &Pubkey, user_registry: &Pubkey) -> Instruction {
    let (config, _) = config_pda();
    Instruction {
        program_id: private_transfer::ID,
        accounts: private_transfer::accounts::AdminUserAction {
            admin: *admin,
            config,
            user_registry: *user_registry,
        }
        .to_account_metas(None),
        data: private_transfer::instruction::ReactivateUser {}.data(),
    }
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[test]
fn test_initialize() {
    let (mut svm, admin, _user) = setup();

    let ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[ix], &admin, &[&admin]);

    let (config_key, _) = config_pda();
    let config_acc = svm
        .get_account(&config_key)
        .expect("Config account missing");

    assert_eq!(config_acc.owner, private_transfer::ID);
    assert!(config_acc.data.len() > 0);
}

#[test]
fn test_initialize_fee_too_high() {
    let (mut svm, admin, _user) = setup();

    let ix = initialize_ix(&admin.pubkey(), 501, 1_000_000_000);
    send_tx_expect_err(&mut svm, &[ix], &admin, &[&admin]);
}

#[test]
fn test_initialize_zero_transfer_cap() {
    let (mut svm, admin, _user) = setup();

    let ix = initialize_ix(&admin.pubkey(), 50, 0);
    send_tx_expect_err(&mut svm, &[ix], &admin, &[&admin]);
}

#[test]
fn test_register_user() {
    let (mut svm, admin, user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let reg_ix = register_user_ix(&user.pubkey());
    send_tx(&mut svm, &[reg_ix], &user, &[&user]);

    let (ur_key, _) = user_registry_pda(&user.pubkey());
    let ur_acc = svm.get_account(&ur_key).expect("UserRegistry missing");

    assert_eq!(ur_acc.owner, private_transfer::ID);
    assert!(ur_acc.data.len() > 0);
}

#[test]
fn test_register_user_when_paused() {
    let (mut svm, admin, user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let pause_ix = update_config_ix(&admin.pubkey(), None, None, Some(true));
    send_tx(&mut svm, &[pause_ix], &admin, &[&admin]);

    let reg_ix = register_user_ix(&user.pubkey());
    send_tx_expect_err(&mut svm, &[reg_ix], &user, &[&user]);
}

#[test]
fn test_update_config() {
    let (mut svm, admin, _user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let update_ix = update_config_ix(&admin.pubkey(), Some(100), Some(2_000_000_000), Some(true));
    send_tx(&mut svm, &[update_ix], &admin, &[&admin]);

    let unpause_ix = update_config_ix(&admin.pubkey(), None, None, Some(false));
    send_tx(&mut svm, &[unpause_ix], &admin, &[&admin]);
}

#[test]
fn test_update_config_fee_too_high() {
    let (mut svm, admin, _user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let update_ix = update_config_ix(&admin.pubkey(), Some(501), None, None);
    send_tx_expect_err(&mut svm, &[update_ix], &admin, &[&admin]);
}

#[test]
fn test_update_config_unauthorized() {
    let (mut svm, admin, user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let update_ix = update_config_ix(&user.pubkey(), Some(100), None, None);
    send_tx_expect_err(&mut svm, &[update_ix], &user, &[&user]);
}

#[test]
fn test_deactivate_user() {
    let (mut svm, admin, user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let reg_ix = register_user_ix(&user.pubkey());
    send_tx(&mut svm, &[reg_ix], &user, &[&user]);

    let (ur_key, _) = user_registry_pda(&user.pubkey());
    let deactivate_ix = deactivate_user_ix(&admin.pubkey(), &ur_key);
    send_tx(&mut svm, &[deactivate_ix], &admin, &[&admin]);

    let ur_acc = svm.get_account(&ur_key).expect("UserRegistry missing");
    assert_eq!(ur_acc.owner, private_transfer::ID);
}

#[test]
fn test_deactivate_user_unauthorized() {
    let (mut svm, admin, user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let reg_ix = register_user_ix(&user.pubkey());
    send_tx(&mut svm, &[reg_ix], &user, &[&user]);

    let (ur_key, _) = user_registry_pda(&user.pubkey());
    let deactivate_ix = deactivate_user_ix(&user.pubkey(), &ur_key);
    send_tx_expect_err(&mut svm, &[deactivate_ix], &user, &[&user]);
}

#[test]
fn test_reactivate_user() {
    let (mut svm, admin, user) = setup();

    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    let reg_ix = register_user_ix(&user.pubkey());
    send_tx(&mut svm, &[reg_ix], &user, &[&user]);

    let (ur_key, _) = user_registry_pda(&user.pubkey());

    let deactivate_ix = deactivate_user_ix(&admin.pubkey(), &ur_key);
    send_tx(&mut svm, &[deactivate_ix], &admin, &[&admin]);

    let reactivate_ix = reactivate_user_ix(&admin.pubkey(), &ur_key);
    send_tx(&mut svm, &[reactivate_ix], &admin, &[&admin]);
}

#[test]
fn test_full_lifecycle() {
    let (mut svm, admin, user) = setup();

    // 1. Initialize
    let init_ix = initialize_ix(&admin.pubkey(), 50, 1_000_000_000);
    send_tx(&mut svm, &[init_ix], &admin, &[&admin]);

    // 2. Register user
    let reg_ix = register_user_ix(&user.pubkey());
    send_tx(&mut svm, &[reg_ix], &user, &[&user]);

    // 3. Update config (change fee)
    let update_ix = update_config_ix(&admin.pubkey(), Some(100), None, None);
    send_tx(&mut svm, &[update_ix], &admin, &[&admin]);

    // 4. Deactivate user
    let (ur_key, _) = user_registry_pda(&user.pubkey());
    let deactivate_ix = deactivate_user_ix(&admin.pubkey(), &ur_key);
    send_tx(&mut svm, &[deactivate_ix], &admin, &[&admin]);

    // 5. Reactivate user
    let reactivate_ix = reactivate_user_ix(&admin.pubkey(), &ur_key);
    send_tx(&mut svm, &[reactivate_ix], &admin, &[&admin]);

    // 6. Pause protocol
    let pause_ix = update_config_ix(&admin.pubkey(), None, None, Some(true));
    send_tx(&mut svm, &[pause_ix], &admin, &[&admin]);

    // 7. Unpause protocol
    let unpause_ix = update_config_ix(&admin.pubkey(), None, None, Some(false));
    send_tx(&mut svm, &[unpause_ix], &admin, &[&admin]);
}
