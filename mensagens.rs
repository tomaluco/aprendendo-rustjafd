#[derive(Debug)]
struct Remetente {
    name: String,
    active: bool,
    enviou: bool,
}
#[derive(Debug)]
struct Destinatario {
    name: String,
    active: bool,
    recebeu: bool,
    leu: bool,
}
impl Destinatario {
    fn msg_recebida(&mut self){
        self.recebeu = true;
    }
    fn msg_read(&mut self){
        self.leu = true;
    }
    fn login(&mut self){
        self.active = true;
    }
    fn logout(&mut self){
        self.active = false;
    }
}
impl Remetente {
    fn online(&self) -> bool{
        self.active
    }
    fn login(&mut self){
        self.active = true;
    }
    fn logout(&mut self){
        self.active = false;
    }
    fn enviou_msg(&mut self){
        self.enviou = true;
    }
    fn enviar_msg(&self, mensagem: String, destinatario: &Destinatario){
        let assin: String = self.assinatura(mensagem);
        let dest: &String = &destinatario.name;
        println!("{} \n Mensagem enviada para {:?}", assin, dest)
    }
    fn assinatura(&self, mut texto: String) -> String{
        texto.push_str(" - Enviado por ");
        texto.push_str(&self.name);
        texto
    }
}
use std::io;
fn ler_linha() -> String {
    let mut entrada: String = String::new();
    io::stdin()
        .read_line(&mut entrada)
        .expect("Erro ao ler entrada");
    entrada.trim().to_string()
}
/*fn enviar_mensagem(mensagem: String, destinatario: &Destinatario, remetente: &Remetente){
    println!("Digite a mensagem: ");
    let mut mensagem: String = ler_linha();
    let remet: &String = &remetente.name;
    let dest: &String = &destinatario.name;
    let assinatura: String = adicionar_assinatura(mensagem, remet, remetente);
    println!("{} \n Mensagem enviada para {:?}", assinatura, &dest)
}*/
fn main(){
    let mut carlinhos = Remetente {
        name: String::from("Carlinhos"),
        enviou: false,
        active: false,
    };
    let mut cleide = Destinatario {
        name: String::from("Cleide"),
        recebeu: false,
        leu: false,
        active: false,
    };
    println!("Digite a mensagem: ");
    let mensagem: String = ler_linha();
    carlinhos.login();
    carlinhos.enviar_msg(mensagem, &cleide);
    carlinhos.enviou_msg();
    cleide.login();
    cleide.msg_recebida();
    cleide.msg_read();
    /*let destinatario = Destinatario {
        name: String::from("Carlinhos"),
        active: true,
    };
    let remetente = Remetente {
        name: String::from("Cleide"),
        active: true,
    };
    enviar_mensagem(mensagem, &destinatario, &remetente)*/
}
fn contar_caracteres(texto: &String) -> usize {
    texto.chars().count()
}
/*fn adicionar_assinatura(mut texto: String, nomeremetente: &String, remetente: &Remetente) -> String {
    texto.push_str(" -Enviado por ");
    texto.push_str(&remetente.name);
    texto
}*/