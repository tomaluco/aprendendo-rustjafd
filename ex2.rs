// Problema 2: Conserte o código abaixo

/*fn main() {
    let a1 = 40;
    let a2 = a1;
    a2 = a1 - 2; // não modifique esta linha
    println!("a1 é: {} e a2 é: {}", a1, a2);
}*/
// Solução
fn main() {
    let a1 = 40;
    let mut a2 = a1;
    a2 = a1 - 2; // não modifique esta linha
    println!("a1 é: {} e a2 é: {}", a1, a2);
}
