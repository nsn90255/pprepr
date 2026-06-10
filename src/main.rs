use std::env;
use std::process;
use std::fs;
use std::io::Error;
use std::collections::HashMap;

fn splice_lines(src : String) -> String {
    
    if src.len() == 0 {
        println!("The file was empty");
        process::exit(1);
    }
    let mut spliced = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();
        
    while let Some(c) = chars.next() {
        if c == '\\' && chars.peek() == Some(&'\n') {
            chars.next();
            continue;
        } else {
            spliced.push(c);
        }
    }
    spliced.shrink_to_fit();
    spliced
}

/*
 * this function takes in a string from
 *  -D name
 *  -Dname
 *  --define-macro=name
 *  --define-macro name
 *  -D name=definition 
 *  -Dname=definition 
 *  --define-macro=name=definition
 *  --define-macro name=definition
 *
 *  and composes a tupple corresponding to the key value pair
 *  for lone defines, (key, true) is sufficient
 */
fn get_name_def (name_def : &str) -> (String, String) {
   
    let mut name : String = String::with_capacity(name_def.len());
    let mut definition : String = String::with_capacity(name_def.len());
    let mut reached_hashtag : bool = false;

    for c in name_def.chars() 
    {
        if c == '=' 
        {
            reached_hashtag = true;
            continue;
        }
        if !reached_hashtag 
        {
            name.push(c);
        }
        else
        {
            definition.push(c);
        }
    }
    if name.len() == 0
    {
        println!("Missing macro parameter(s)");
        process::exit(1);
    }

    if definition.len() == 0
    {
        return (name, "true".to_string())
    }
    else
    {
        return (name, definition);
    }
}
fn get_cc_def(args : &[String], defines : &mut HashMap<String, String>) {

    /* Need :   -D name
     *          -Dname
     *          --define-macro=name
     *          --define-macro name
     *          -D name=definition 
     *          -Dname=definition 
     *          --define-macro=name=definition
     *          --define-macro name=definition
     *          -U name
     *          -Uname
     *          --undefine-macro=name
     *          --undefine-macro name
     *
     * For each of these, if the commandline construction is a pair
     * ie -DsexGaming=meow then, the pair (sexGaming, meow) is added
     * to the dictionary with the defines. In the case of a lone key,
     * it is set to true as (solitaryKey, True)
     */
    let args_length : usize = args.len();
    let mut i : usize = 2;
    // TODO : make sure it works
    while i < args_length {
        // address of current arg
        let s : &String = &args[i]; 
        match s.as_str() {
            "-U" | "--undefine-macro" => {
                if i + 1 < args_length
                { 
                    defines.remove(&args[i + 1]);
                    i += 1;
                } 
                else 
                {
                    println!("No macro specified for undefine.");
                    process::exit(1);
                }
            }
            "-D" | "--define-macro" => {
                if i + 1 < args_length 
                {
                    let (name, def) = get_name_def(&args[i + 1]);
                    defines.insert(name, def);
                    i += 1;
                } 
                else
                {
                    println!("Error defining macro, check that all parameters where specified");
                    process::exit(1);
                }
            }
            _ if s.starts_with("--undefine-macro=") => {
                let name : String = s["--undefine-macro=".len()..].to_string();
                defines.remove(&name);
            }
            _ if s.starts_with("-U") => {
                let name : String = s["-U".len()..].to_string();
                defines.remove(&name);
            }
            _ if s.starts_with("--define-macro=") => {
                let (name, def) = get_name_def(&s["--define-macro=".len()..]);
                defines.insert(name, def);
            }
            _ if s.starts_with("-D") => {
                let (name, def) = get_name_def(&s["-D".len()..]);
                defines.insert(name, def);
            }
            //fuck off
            _ => {
                println!("Wrong syntax or parsing error of comand line (un)defines");
                process::exit(1);
            }
        } 
        i += 1;
    }
}

fn remove_comments(src : &str) -> String {
    let mut clean_src : String = String::with_capacity(src.len());
    let mut chars = src.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '/' && chars.peek() == Some(&'/') {
            chars.next();

            while chars.peek() != Some(&'\n') {
                chars.next();
            }
            continue;
        }
        if c == '/' && chars.peek() == Some(&'*') {
            chars.next();

            while let Some(next_c) = chars.next() {
                if next_c == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    break;
                }
            }
            continue;
        }
        clean_src.push(c);
    }
    clean_src
}

fn main() {
    let args : Vec<String> = env::args().collect();    
    
    if !(args.len() > 1) {
        println!("No arguments provided");
        process::exit(1);
    }

    let given_src : String = env::args().nth(1).expect("No path given for the source");
    let path = std::path::PathBuf::from(given_src);
    println!("The path is {:?}", path);

    let contents : Result<String, Error> = fs::read_to_string(path);
    match contents {
        Ok(ref result) => println!("The contents of the file are :\n{}", result),
        Err(e) => {
            println!("Error opening file : {}", e);
            process::exit(1);
        }
    }

    // splice lines
    let spliced_src : String = splice_lines(contents.unwrap());
    println!("The spliced source is :\n{}", spliced_src);

    // remove comments
    let clean_src : String = remove_comments(&spliced_src);
    println!("The clean source is :\n{}", clean_src);
    
    // get comand line defines
    let mut define_map : HashMap<String, String> = HashMap::new();
    get_cc_def(&args, &mut define_map);

    

    //let include_src : String = include_headers(&clean_src);

    //let no_def_src : String = get_defines(spliced_src, defines);


    process::exit(0);
}
