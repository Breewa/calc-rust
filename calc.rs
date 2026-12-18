fn conta(a: &mut f64, leitor: &Vec<char>, i: usize)
{
    *a*=10.0;
    if leitor[i] == '1' {*a+=1.0;}
    if leitor[i] == '2' {*a+=2.0;}
    if leitor[i] == '3' {*a+=3.0;}
    if leitor[i] == '4' {*a+=4.0;}
    if leitor[i] == '5' {*a+=5.0;}
    if leitor[i] == '6' {*a+=6.0;}
    if leitor[i] == '7' {*a+=7.0;}
    if leitor[i] == '8' {*a+=8.0;}
    if leitor[i] == '9' {*a+=9.0;}
}

fn erro() -> !
{
    println!("Error, invalid");
    std::process::exit(1);
}

fn main()
{
    let mut a: f64 = 0.0;
    let mut b: f64 = 0.0;
    let mut resultado: f64 = 0.0;
    let mut simbolo;
    let mut inicial = true;
    let mut menos = false;
    let mut menosb = false;
    let mut i: usize = 0;
    
    let frase: String = std::env::args().skip(1).collect();
    let tamanho = frase.len();

    if tamanho < 1
    {
        println!("Type calc --help");
        std::process::exit(0);
    }

    if tamanho == 6
    {
        if frase == "--help"
        {
            println!("This calculator can only do 1 calculation per time");
            println!("+ -> for additions\n- -> for subtractions\n* -> for multiplications\n/ -> for divisions");
            println!("The correct format to use this program is for example: 'calc 13+2'");
            std::process::exit(0);
        }
    }

    let leitor: Vec<char> = frase.chars().collect();

    loop
    {
        if i == tamanho
        {
            erro();
        }

        if inicial && !menos && leitor[i] == '-'
        {
            menos=true;
            i+=1;
            continue;
        }

        if inicial && menos && leitor[i] == '-'
        {
            menos=false;
            i+=1;
            continue;
        }

        if leitor[i] >= '0' && leitor[i] <= '9'
        {
            inicial=false;
            conta(&mut a, &leitor, i);
            i+=1;
            continue;
        }

        if !inicial && (leitor[i] == '+' || leitor[i] == '-' || leitor[i] == '*' || leitor[i] == '/')
        {
            simbolo = leitor[i];
            i+=1;
            break;
        }

        erro();
    }

    inicial=true;
    loop
    {
        if i == tamanho
        {
            erro();
        }

        if simbolo == '*' || simbolo == '/'
        {
            break;
        }

        if simbolo == '+' && leitor[i] == '-'
        {
            simbolo = '-';
            i+=1;
            continue;
        }

        if simbolo == '-' && leitor[i] == '-'
        {
            simbolo = '+';
            i+=1;
            continue;
        }

        if leitor[i] >= '0' && leitor[i] <= '9'
        {
            inicial=false;
            conta(&mut b, &leitor, i);
            i+=1;
            break;
        }

        erro();
    }

    while i < tamanho
    {
        if inicial && !menosb && leitor[i] == '-'
        {
            menosb=true;
            i+=1;
            continue;
        }

        if inicial && menosb && leitor[i] == '-'
        {
            menosb=false;
            i+=1;
            continue;
        }

        if leitor[i] >= '0' && leitor[i] <= '9'
        {
            inicial=false;
            conta(&mut b, &leitor, i);
            i+=1;
            continue;
        }

        erro();
    }

    if menos
    {
        a*=-1.0;
    }
    
    if menosb
    {
        b*=-1.0;
    }

    if simbolo == '+' {resultado = a+b;}
    if simbolo == '-' {resultado = a-b;}
    if simbolo == '*' {resultado = a*b;}
    if simbolo == '/' {resultado = a/b;}
    println!("{resultado}");
}





