pub fn encrypt_by_repeated_key(plaintext: &[u8], key: &[u8]) -> Vec<u8> {
    plaintext
        .chunks(key.len())
        .fold(Vec::<u8>::with_capacity(plaintext.len()), |mut acc, a| {
            for i in 0..key.len().min(a.len()) {
                acc.push(a[i] ^ key[i]);
            }
            acc
        })
}

#[test]
fn test_encrypt_key() {
    let key = b"ICE";
    let plaintext = b"Burning 'em, if you ain't quick and nimble
I go crazy when I hear a cymbal";
    let cipher_text = encrypt_by_repeated_key(plaintext, key);
    let mut rs = "".to_string();
    for v in cipher_text {
        rs.push_str(&format!("{:02x}", v));
    }
    assert_eq!(
        rs,
        "0b3637272a2b2e63622c2e69692a23693a2a3c6324202d623d63343c2a26226324272765272a282b2f20430a652e2c652a3124333a653e2b2027630c692b20283165286326302e27282f"
    );
}
