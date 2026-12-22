fn main()
{
    let mut a: f64 = 0.0;
    let mut b: f64 = 0.0;
    let mut resultado: f64 = 0.0;
    let mut i: usize = 0;
    let mut simbolo: char = '\0';
    let mut conta2 = false;

    let frase: String = std::env::args().skip(1).collect();
    let tamanho: usize = frase.len();

    if tamanho == 0
    {
        println!("type 'calc --help' for information of how to use this program");
        std::process::exit(1);
    }

    if frase == "--help"
    {
        help();
    }

    let leitor: Vec<char> = frase.chars().collect();

    ler(&mut a, &mut simbolo, &leitor, &mut i, tamanho, &mut conta2);
    trocar(&mut simbolo, &leitor, &mut i, tamanho);
    ler(&mut b, &mut simbolo, &leitor, &mut i, tamanho, &mut conta2);
    terminar(a, b, &mut resultado, simbolo);
    println!("{resultado}");
}

fn ler(a: &mut f64, simbolo: &mut char, leitor: &Vec<char>, i: &mut usize, tamanho: usize, conta2: &mut bool)
{
    let mut inicial = true;
    let mut menos = false;
    let mut ponto = false;
    let mut valor: f64 = 10.0;

    while *i < tamanho
    {
        if *i == tamanho
        {
            erro();
        }

        if inicial && !menos && leitor[*i] == '-'
        {
            menos=true;
            *i+=1;
            continue;
        }

        if inicial && menos && leitor[*i] == '-'
        {
            menos=false;
            *i+=1;
            continue; 
        }

        if !inicial && !ponto && leitor[*i] == '.'
        {
            ponto=true;
            *i+=1;
            continue;
        }

        if !inicial && (leitor[*i] == '-' || leitor[*i] == '+' || leitor[*i] == '*' || leitor[*i] == '/')
        {
            if *conta2
            {
                println!("This calculator cannot do more than 1 accout at a time");
                println!("Type 'calc --help' for information");
                std::process::exit(1);
            }
            *conta2=true;
            if menos {*a*=-1.0}
            *simbolo=leitor[*i];
            *i+=1;
            return;
        }

        if leitor[*i] >= '0' && leitor[*i] <= '9'
        {
            inicial=false;
            conta(a, leitor, i, &mut valor, ponto);
            *i+=1;
            continue;
        }
      
        erro();
    }
    if inicial {erro();}
    if menos {*a*=-1.0;}
}

fn trocar(simbolo: &mut char, leitor: &Vec<char>, i: &mut usize, tamanho: usize)
{
    loop
    {
        if *i >= tamanho
        {
            erro();
        }

        if *simbolo == '/' || *simbolo == '*'
        {
            return;
        }

        if *simbolo == '-' && leitor[*i] == '-'
        {
            *simbolo='+';
            *i+=1;
            continue;
        }

        if *simbolo == '+' && leitor[*i] == '-'
        {
            *simbolo='-';
            *i+=1;
            continue;
        }

        if leitor[*i] >= '0' && leitor[*i] <= '9'
        {
            return;
        }

        erro();
    }
}

fn conta(a: &mut f64, leitor: &Vec<char>, i: &mut usize, valor: &mut f64, ponto: bool)
{
    if ponto
    {
        *a = *a + ((leitor[*i] as u8 - b'0') as f64 / *valor);
        *valor*=10.0;
    }
    else
    {
        *a = *a * 10.0 + (leitor[*i] as u8 - b'0') as f64;
    }
}

fn terminar(a: f64, b: f64, resultado: &mut f64, simbolo: char) -> f64
{
    if simbolo == '+' {*resultado = a + b;}
    if simbolo == '-' {*resultado = a - b;}
    if simbolo == '*' {*resultado = a * b;}
    if simbolo == '/' {*resultado = a / b;}
    return *resultado;
}

fn help() -> !
{ 
    println!("This calculator can only do 1 calculation per time");
    println!("+ -> for additions\n- -> for subtractions\n* -> for multiplications\n/ -> for divisions");
    println!("The correct format to use this program is for example: 'calc 13+2'");
    std::process::exit(0);
}

fn erro() -> !
{
    println!("Error, invalid");
    std::process::exit(1);
}
