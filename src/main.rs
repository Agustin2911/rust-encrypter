use std::{env, fs, u8};


fn encrypt_file(path:String,password:String){


        let content= fs::read(path).expect("the file doesnt exist!");
    
        let lenght=password.len();

        let mut cont=0;
        
        let mut encoded_content:Vec<u8>=Vec::new();
        
        let password_encoded=password.as_bytes();
        
        
        for i in content{
          encoded_content.push(i^password_encoded[cont]);  
          cont+=1;
          if cont==lenght{
            cont=0
            }
        }

        println!("aaaaaaaaaa"); 
        let home=env::var("HOME").expect("error at getting the variable");
        println!("{}",home);
        fs::write(home+"/lock_arch.bin", encoded_content).expect("error at creatin the encoded file");
}


fn decode_a_file(path:String,password:String){

    let content=fs::read(path).expect("file doesnt exist");

    let password_encode=password.as_bytes();

    let lenght_password=password.len();

    let mut cont=0;

    let mut decode_content: Vec<u8>=Vec::new();

    for i in content{
    
        decode_content.push(i^password_encode[cont]);
        
        cont+=1;
        if lenght_password==cont{
            cont=0;
        }

    }

    let home=env::var("HOME").expect("error at getting the variable");

    fs::write(home+"/arch_decoded.txt", decode_content).expect("the system couldnt write the file");

}


fn main (){
    


    let mut args:Vec<String>=env::args().collect();
    

    //-en(encode) -de (decode) -pa(path) -ps(password)
    
    let mut mode:String=String::new();
    let mut path:String=String::new();
    let mut password:String=String::new();
    
    for i in 0..args.len(){
        if (args[i] == "-en" || args[i]== "-de") && mode==""{
            println!("hola");
            mode=std::mem::take(&mut args[i]);
            println!("hola2");
            println!("modo={}",&mode);
        }   

        if args[i]=="-pa" && path==""{

           path=std::mem::take(&mut args[i+1]);
           println!("{}",&path);
        }
       
        if args[i]=="-ps" && password==""{

            password=std::mem::take(&mut args[i+1]);
            println!("{}",&password);
        }


    }

    if !mode.is_empty() && !password.is_empty() && !path.is_empty(){

        if mode=="-en"{

            encrypt_file(path, password);
        }
        else{
            decode_a_file(path, password);
        }
    }

    //decode_a_file("/home/capi29/lock_arch.bin".to_string(), "capitan".to_string());

    


}
