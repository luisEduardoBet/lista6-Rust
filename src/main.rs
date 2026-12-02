use std::fs::{self, File, OpenOptions};
use std::io::{self, BufWriter, Write};
use std::time::Instant;
use rand::{self}; 
use num_bigint::{self, BigInt, BigRng010, BigUint};
use num_traits::{One, Zero};



// Retorna se é um possível primo. 
pub fn talvez_primo(n: &BigUint) -> bool{

    let primos:Vec<u32> = vec![3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

    for i in primos{

        let x =  BigUint::from(i);

        if *n == x{
            return true;
        }

        if (n % x).is_zero(){
            return false;     
        }
    }
    true
}

pub fn eh_primo(n: &BigUint, round: u64) -> bool{

    let dois = BigUint::from(2u32);
    let tres = BigUint::from(3u32);


    let mut s:u64 = 0; 

    let mut d = n - BigUint::one(); 
    if *n < dois {
        return false;
    }
    if *n == dois || *n == tres {
        return true;
    }



    while !d.bit(0){
        d = d >> 1u64;
        s+=1;
    }


    let mut rng = rand::rng();
    'witness: for _ in 0..round {
        let a = rng.random_biguint_range(&BigUint::from(2u32), &(n - (1u32)));
        let mut x = a.modpow(&d, n);
        
        if x.is_one() || x == n - 1u32 {
            continue 'witness;
        }

        for _ in 0..s - 1 {
            x = x.modpow(&BigUint::from(2u32), n);
            if x == n - 1u32 {
                continue 'witness;
            }
        }
        return false;
    }
    true

}


fn gera_primo(n: u32) -> BigUint{ 

    let mut rng =  rand::rng();

    let max = BigUint::from(BigUint::one() << n);
    let min = BigUint::from(BigUint::one() << (n-1));

    let mut num =  rng.random_biguint_range(&min, &max);


    if !num.bit(0){ 
        num += BigUint::one();
    }
    loop {
        while !talvez_primo(&num) {
            num += BigUint::from(2u32);
            if num >= max {
                num = min.clone() | BigUint::one();
            }
        }

        if eh_primo(&num, 128) {
            return num;
        }

        num += BigUint::from(2u32);
        if num >= max {
            num = min.clone() | BigUint::one();
        }
    }

}

pub fn euclides_estendido(a: &BigUint, b: &BigUint) -> (BigInt, BigInt, BigInt) {
    let one = BigInt::one();
    let zero = BigInt::zero();

    let mut r = BigInt::from(a.clone());
    let mut r1 = BigInt::from(b.clone());
    let mut u = one.clone();
    let mut v = zero.clone();
    let mut u1 = zero.clone();
    let mut v1 = one.clone();

    while !r1.is_zero() {
        let q = &r / &r1;

        let rs: BigInt = r;
        let us = u;
        let vs = v;

        let r1_ant = r1;
        let u1_ant = u1;
        let v1_ant = v1;

        r = r1_ant.clone();
        u = u1_ant.clone();
        v = v1_ant.clone();

        r1 = rs - &q * r1_ant;
        u1 = us - &q * u1_ant;
        v1 = vs - &q * v1_ant;
    }

    (r, u, v)
}



pub fn mdc(a: &BigUint, b: &BigUint) -> BigUint {
    let mut x = a.clone();
    let mut y = b.clone();
    while !y.is_zero() {
        let r = &x % &y;
        x = y;
        y = r;
    }
    x
}


pub fn gerar_chaves(n:u32) -> ((BigUint, BigUint),(BigUint, BigUint)){ 
    
    let one = BigUint::ONE;
    let mut rng = rand::rng();
    let max_public = BigUint::from(65537u32);

    let dois = BigUint::from(2u32); 
    let key_size = n;
    let p = gera_primo(key_size); 
    let mut q = gera_primo(key_size);

   // println!("p: {:#?} | q: {:#?}", p, q);

    while p == q{
        q = gera_primo(key_size);
    }

    let n =  &p * &q; 
    let euler_tot =  (&p - &one) * (&q - &one);
    
    let mut e = rng.random_biguint_range(&dois, &max_public);
    let (mut mdc, mut x1, _) = euclides_estendido(&e, &euler_tot);

    while !mdc.is_one(){
        e =  rng.random_biguint_range(&dois, &max_public);
        (mdc, x1, _) = euclides_estendido(&e, &euler_tot);
    }


    let aux = BigInt::from(euler_tot.clone());
    let normalizado = (((x1 % &aux) + &aux) % &aux).to_biguint().unwrap(); 


    
    let public_key =  (n.clone(), e);
    let private_key = (n, normalizado);
    
    (public_key, private_key)


}


pub fn encrypt(key: &(BigUint, BigUint), path: &str, out_path: &str) -> io::Result<()> {
    let (n, exp) = key;

    let dados = fs::read(path)?;
    let mut out = BufWriter::new(File::create(out_path)?);

    for byte in dados {
        let m = BigUint::from(byte);
        let c = m.modpow(exp, n);
        writeln!(out, "{:x}", c)?;
    }

    out.flush()
}


pub fn decrypt(key: &(BigUint, BigUint), path: &str, out_path: &str) -> io::Result<()> {
    let (n, exp) = key;

    let texto: String = fs::read_to_string(path)?;
    let mut bytes = Vec::new();

    for linha in texto.lines() {
        let c = BigUint::parse_bytes(linha.trim().as_bytes(), 16)
            .expect("linha inválida");
        let m = c.modpow(exp, n);
        bytes.push(m.to_bytes_be()[0]); 
    }

    fs::write(out_path, bytes)
}


// -----------------------------  Fatoracao ----------------------------------------------

pub fn fatorar_forca_bruta(n: &BigUint) -> Option<(BigUint, BigUint)> {
    let two = BigUint::from(2u32);
    if !n.bit(0) {
        return Some((two.clone(), n / &two));
    }

    let limite = n.sqrt();
    let mut i = BigUint::from(3u32);
    while i <= limite {
        if (n % &i).is_zero() {
            return Some((i.clone(), n / &i));
        }
        i += &two;
    }
    None
}

pub fn fatorar_pollard_rho(n: &BigUint) -> Option<(BigUint, BigUint)> {
    let one = BigUint::one();
    let two = BigUint::from(2u32);

    if !n.bit(0) {
        return Some((two.clone(), n / &two));
    }
    if eh_primo(n, 20) {
        return None;
    }

    let mut rng = rand::rng();
    let f = |x: &BigUint, c: &BigUint, m: &BigUint| -> BigUint { ((x * x) + c) % m };

    loop {
        let c = rng.random_biguint_range(&one, n);
        let mut x = rng.random_biguint_range(&two, n);
        let mut y = x.clone();
        let mut d = one.clone();

        while d == one {
            x = f(&x, &c, n);
            y = f(&f(&y, &c, n), &c, n);

            let diff = if x >= y { &x - &y } else { &y - &x };
            d = mdc(&diff, n);
        }

        if &d != n {
            return Some((d.clone(), n / &d));
        }
    }
}









fn main() -> io::Result<()>{ 



    let mut arquivo = OpenOptions::new()
        .create(true)
        .write(true)
        .open("./tempos.txt")?;


    let vetor = vec![8,16,32,64,128,256,512,1024]; 
     
        let inicio_chave = Instant::now();
        let (public, private) =  gerar_chaves(1024);
        let fim_chave = inicio_chave.elapsed().as_secs_f64();


        encrypt(&public, "./arquivo.txt", "./arq_cifrado")?;
        println!("cifrado!");

        decrypt(&private, "./arq_cifrado", "decifrado.txt")?;
        println!("decifrado!");



   /*  for i in vetor{ 

        let inicio_chave = Instant::now();
        let (public, private) =  gerar_chaves(i);
        let fim_chave = inicio_chave.elapsed().as_secs_f64(); 


        // encrypt(&public, "./arquivo.txt", "./arq_cifrado")?;
        // println!("cifrado!");

        // decrypt(&private, "./arq_cifrado", "decifrado.txt")?;
        // println!("decifrado!");

        let mut fim_brute:f64 = 0.0;
        let mut fim_pollard:f64 = 0.0;

        if i <= 32 {

            let inicio_brute = Instant::now(); 
            let brute =  fatorar_forca_bruta(&public.0);
            fim_brute = inicio_brute.elapsed().as_secs_f64();

            let unwapred = brute.unwrap();
            let teste = unwapred.0 * unwapred.1; 

            assert_eq!(public.0, teste, "forca bruta,ok");

        
            let inicio_pollard = Instant::now();
            let x = fatorar_pollard_rho(&public.0);
            fim_pollard = inicio_pollard.elapsed().as_secs_f64();

            let unwraped2 = x.unwrap(); 
            let teste2 = unwraped2.0 * unwraped2.1; 



            assert_eq!(public.0, teste2, "pollard, ok");

            
        }


        writeln!(arquivo, "{:#?}, {:#?},{:#?},{:#?}", i,fim_chave, fim_brute, fim_pollard)?;

    } */

    Ok(())

}

