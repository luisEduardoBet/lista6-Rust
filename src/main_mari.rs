use rand::Rng;

// Exponenciação modular: (base^exp) % modulus
fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    if modulus == 1 {
        return 0;
    }
    let mut result: u128 = 1;
    let mut b: u128 = (base % modulus) as u128;
    let m: u128 = modulus as u128;

    while exp > 0 {
        if exp % 2 == 1 {
            result = (result * b) % m;
        }
        b = (b * b) % m;
        exp /= 2;
    }
    result as u64
}




// Máximo Divisor Comum (Algoritmo de Euclides simples)
fn mdc(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

// Algoritmo de Euclides Estendido: a*x + b*y = mdc(a, b)
fn euclides_estendido(a: i128, b: i128) -> (i128, i128, i128) {
    if a == 0 {
        return (b, 0, 1);
    }
    let (g, x1, y1) = euclides_estendido(b % a, a);
    let x = y1 - (b / a) * x1;
    let y = x1;
    (g, x, y)
}

// Inverso modular: encontra `d` tal que (e * d) % phi == 1
fn inverso_modular(e: u64, phi: u64) -> Option<u64> {
    let (g, x, _) = euclides_estendido(e as i128, phi as i128);
    if g != 1 {
        return None;
    }
    let phi_i128 = phi as i128;
    let d = ((x % phi_i128) + phi_i128) % phi_i128;
    Some(d as u64)
}

// Teste de primalidade de Miller-Rabin
fn eh_primo(n: u64, k: u32) -> bool {
    if n < 2 {
        return false;
    }
    if n == 2 || n == 3 {
        return true;
    }
    if n % 2 == 0 {
        return false;
    }

    let mut d = n - 1;
    let mut r = 0;
    while d % 2 == 0 {
        d /= 2;
        r += 1;
    }

    let mut rng = rand::thread_rng();
    'witness: for _ in 0..k {
        let a = rng.gen_range(2..=n - 2);
        let mut x = mod_pow(a, d, n);
        
        if x == 1 || x == n - 1 {
            continue 'witness;
        }

        for _ in 0..r - 1 {
            x = mod_pow(x, 2, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}

// Gera um primo aleatório 
fn gerar_primo(bits: u32) -> u64 {
    let mut rng = rand::thread_rng();
    let min = 1u64 << (bits - 1);
    let max = (1u64 << bits) - 1;
    
    loop {
        let candidato = rng.gen_range(min..=max) | 1;
        if eh_primo(candidato, 20) {
            return candidato;
        }
    }
}

// Gera o par de chaves ((e, n), (d, n)) para um módulo
fn gerar_chaves(bits: u32) -> ((u64, u64), (u64, u64)) {
    let bits_p = bits / 2;
    let bits_q = bits - bits_p;

    let p = gerar_primo(bits_p);
    let mut q = gerar_primo(bits_q);
    while q == p {
        q = gerar_primo(bits_q);
    }

    let n = p * q;
    let phi = (p - 1) * (q - 1);

    let mut e = if phi > 65537 { 65537 } else { 3 };
    let mut d = inverso_modular(e, phi);

    while d.is_none() {
        e += 2;
        d = inverso_modular(e, phi);
    }

    ((e, n), (d.unwrap(), n))
}

fn main() {
    let res_mod_pow = mod_pow(2, 5, 7);
    assert_eq!(res_mod_pow, 4);
    println!("mod_pow(2, 5, 7) = {}", res_mod_pow); // 4

    let res_mdc = mdc(30, 24);
    assert_eq!(res_mdc, 6);
    println!("mdc(30, 24) = {}", res_mdc); // 6

    let res_inverso = inverso_modular(3, 40);
    assert_eq!(res_inverso, Some(27));
    println!("inverso_modular(3, 40) = {}", res_inverso.unwrap()); // 27

    let p1 = eh_primo(17, 20); // True
    let p2 = eh_primo(104729, 20); // True
    let p3 = eh_primo(18, 20); // True
    let p4 = eh_primo(561, 20); // True

    assert!(p1 && p2 && !p3 && !p4);
    println!("eh_primo(17) = {}", p1);
    println!("eh_primo(104729) = {}", p2);
    println!("eh_primo(18) = {}", p3);
    println!("eh_primo(561) = {}", p4);
    let ((e, n), (d, _)) = gerar_chaves(32);
    println!("\nChave Pública: (e = {}, n = {})", e, n);
    println!("Chave Privada: (d = {}, n = {})", d, n);
}