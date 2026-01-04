// Basic example of using shadowpay-zk-auth
// This demonstrates credential creation, login, and authorization

use shadowpay_zk_auth::{
    CredentialBuilder, CredentialType, LoginProof, LoginSession, AuthorizationProof,
};

fn main() -> anyhow::Result<()> {
    println!("ShadowPay ZK Auth Example\n");

    // 1. Create a credential
    println!("1. Creating KYC credential...");
    let credential = CredentialBuilder::new()
        .with_type(CredentialType::KYC)
        .with_user_id("user_123")
        .with_kyc_data(&[
            ("name", "John Doe"),
            ("country", "US"),
            ("verified", "true"),
        ])
        .build()?;
    println!("   ✓ Credential created\n");

    // 2. Generate login challenge
    println!("2. Generating login challenge...");
    let challenge = LoginSession::generate_challenge();
    println!("   ✓ Challenge generated\n");

    // 3. Generate login proof
    println!("3. Generating login proof...");
    let login_proof = LoginProof::generate(&credential, &challenge)?;
    println!("   ✓ Login proof generated\n");

    // 4. Verify login proof
    println!("4. Verifying login proof...");
    login_proof.verify(&challenge)?;
    println!("   ✓ Login proof verified\n");

    // 5. Create session
    println!("5. Creating login session...");
    let verifying_key = credential.verifying_key().to_bytes();
    let session = LoginSession::new(verifying_key);
    println!("   ✓ Session created\n");

    // 6. Generate spending authorization
    println!("6. Generating spending authorization...");
    let auth_proof = AuthorizationProof::generate(
        &credential,
        1000,        // amount
        5000,        // limit
        "0xmerchant_address",
    )?;
    println!("   ✓ Authorization proof generated");
    println!("   Amount: {}", auth_proof.amount());
    println!("   Nullifier: {:?}", auth_proof.nullifier());

    // 7. Verify authorization
    println!("\n7. Verifying authorization proof...");
    auth_proof.verify()?;
    println!("   ✓ Authorization verified\n");

    println!("Example completed successfully!");

    Ok(())
}
