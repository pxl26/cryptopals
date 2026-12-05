use std::{
    cmp::max,
    fs,
    io::{BufReader, Read},
};

use crate::{
    encoding::decode_base64,
    tools::{encrypt::encrypt_by_repeated_key, word_counter::default_score_english},
    util::xor_bytes,
};

fn guess_xor_key(keysize: u8, input: &[u8]) -> Vec<u8> {
    println!("====Key size {keysize}====");
    let mut key = vec![];
    for i in 0..keysize {
        println!(" Key index: {i}");
        let mut partial_cipher = Vec::<u8>::with_capacity(input.len() / (keysize as usize) + 1);
        for j in ((i as usize)..input.len()).step_by(keysize as usize) {
            partial_cipher.push(input[j]);
        }
        let (mut best_candiate, mut best_score) = (0, 999_999.0);
        for xor_candidate in 0..=0xff {
            let partial_plaintex = xor_bytes(
                &partial_cipher,
                &vec![xor_candidate as u8; partial_cipher.len()],
            );
            match default_score_english(&partial_plaintex) {
                Some(score) => {
                    if score < best_score {
                        best_score = score;
                        best_candiate = xor_candidate;
                    }
                }
                None => {}
            };
        }
        key.push(best_candiate);
    }
    key
}

#[test]
fn guess_final() {
    let mut data: Vec<u8> = fs::read("./input/6.txt").unwrap();
    data = decode_base64(&String::from_utf8_lossy(&data)).unwrap();

    let key = guess_xor_key(29, &data);
    let plain_text = encrypt_by_repeated_key(&data, &key);
    println!("{}", String::from_utf8_lossy(&plain_text))
}

fn guess_keysize(input: &[u8]) -> Vec<u8> {
    let max_keysize = 40;
    let mut rs = Vec::<(f64, u8)>::with_capacity(max_keysize - 2 + 1);
    for keysize in 2..=max_keysize {
        let mut pre = vec![];
        let distance = input.chunks_exact(keysize).fold(0, |acc, a| {
            if pre.len() == 0 {
                pre = a.to_vec();
                return 0;
            }
            let rs = acc + hamming_distance(&pre, a);
            pre = a.to_vec();
            rs
        }) as f64
            / (input.len() / keysize * keysize) as f64;
        rs.push((distance, keysize as u8));
    }
    rs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut sorted_keysize = Vec::<u8>::with_capacity(rs.len());
    for v in rs {
        println!("Keysize: {} => {}", v.1, v.0);
        sorted_keysize.push(v.1);
    }
    sorted_keysize
}

#[test]
fn test_guess_keysize() {
    let mut data: Vec<u8> = fs::read("./input/6.txt").unwrap();
    data = decode_base64(&String::from_utf8_lossy(&data)).unwrap();
    guess_keysize(&data);
}

fn hamming_distance(a: &[u8], b: &[u8]) -> u32 {
    if a.len() != b.len() {
        return 0;
    }
    a.iter().zip(b).fold(0, |acc, (&x, &y)| {
        let mut num = x ^ y;
        let mut rs = 0;
        while num > 0 {
            num &= num - 1;
            rs += 1;
        }
        acc + rs
    })
}

#[test]
fn test_hamming_distance() {
    let a = b"this is a test";
    let b = b"wokka wokka!!!";
    println!("Hamming = {}", hamming_distance(a, b))
}
