fn main(){
    let frase: String = String::from("Crossed é muito bom");
    println!("{}", grito(frase));
}
fn grito(mut texto: String) -> String{
    texto.push_str("!");
    texto
}
fn cria() -> String {
    let s = String::from("oi");
    s
}