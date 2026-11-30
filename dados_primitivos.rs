/*
    integers
    floats
    chars
    boolean
*/
pub fn data_types() -> (u8, i8, f32, usize, isize, char, f64, i32) {
    //unsigned
    let unum: u8 = 5; //u8, u16, u32, u64, u128
    //signed
    let snum: i8 = 10; //i32 é padrão
    //floats
    let fnum: f32 = 14.9; //f32, f64 por padrão é f64
    // tipo de alocação para inteiros baseado na arquitetura
    let arch1: usize = 5;
    let arch2: isize = 8;
    // chars
    let caractere: char = 'a';
    //boolean
    let b: bool = false;
    // Alias
    type Idade = u8;
    let idade_yuni: Idade = 19;
    // conversão de tipos de dados
    let ah: i32 = 10;
    let b: f64 = ah as f64;
    //variaveis que retornariam a main quando chamadas
    (unum, snum, fnum, arch1, arch2, caractere, b, ah.into())
}
