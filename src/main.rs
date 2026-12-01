use rand; 
use num_bigint::{self, BigRng010, BigUint};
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



fn main() { 

    let n: u32 = 1024;


    println!("{:#?}",gera_primo(n));



}

