use std::{
    io::{self, Write},
    sync::Mutex,
};
struct Contact {
    first_name: String,
    last_name: String,
    phone: String,
    email: String,
}
static CONTACTS: Mutex<Vec<Contact>> = Mutex::new(Vec::new());
fn main() {
    loop {
        println!("=== Gestionnaire de Contacts ===");
        println!("1. Ajouter un contact");
        println!("2. Afficher les contacts");
        println!("3. Rechercher un contact");
        println!("4. Supprimer un contact");
        println!("5. Quitter");
        print!("> ");
        io::stdout().flush().expect("Impossible de vider stdout");
        let mut choice = String::new();
        io::stdin()
            .read_line(&mut choice)
            .expect("Une erreur est survenue");
        let choice: i64 = match choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Veuillez entrer un nombre valide");
                continue;
            }
        };
        match choice {
            1 => add_contact(),
            2 => show_contacts(),
            3 => seach_contact(),
            4 => delete_contact(),
            5 => break,
            _ => println!("Choix invalide"),
        }
    }
}

fn add_contact() {
    println!("");
    let mut contacts = CONTACTS.lock().unwrap();
    println!("Vous avez choisi d'ajouter un contact.");
    print!("Nom: ");
    io::stdout().flush().expect("Impossible de vider stdout");
    let mut first_name = String::new();
    io::stdin()
        .read_line(&mut first_name)
        .expect("Une erreur est survenue");
    print!("Prenom: ");
    io::stdout().flush().expect("Impossible de vider stdout");
    let mut last_name = String::new();
    io::stdin()
        .read_line(&mut last_name)
        .expect("Une erreur est survenue");

    print!("Numéro de téléphone: ");
    io::stdout().flush().expect("Impossible de vider stdout");
    let mut phone = String::new();
    io::stdin()
        .read_line(&mut phone)
        .expect("Une erreur est survenue");
    print!("Email: ");
    io::stdout().flush().expect("Impossible de vider stdout");
    let mut email = String::new();
    io::stdin()
        .read_line(&mut email)
        .expect("Une erreur est survenue");
    let contact = Contact {
        first_name: first_name.trim().to_string(),
        last_name: last_name.trim().to_string(),
        phone: phone.trim().to_string(),
        email: email.trim().to_string(),
    };
    println!(
        "Nouvaux contact {0} {1} a bien été crée",
        contact.first_name, contact.last_name
    );
    contacts.push(contact);
    println!("");
}

fn show_contacts() {
    println!("Voici la liste de contact");
    let contacts = CONTACTS.lock().unwrap();
    for contact in contacts.iter() {
        println!("\n");
        show_contact(contact);
    }
}

fn seach_contact() {
    println!("Vous pouvez rechercher un contact avec son Nom, Prenom, Télphone ou Email");
    let contacts = CONTACTS.lock().unwrap();
    let mut search = String::new();
    print!(">");
    io::stdout().flush().expect("Impossible de vider stdout");
    io::stdin()
        .read_line(&mut search)
        .expect("Une erreur est survenue");
    let search = search.trim().to_string();
    for contact in contacts.iter() {
        if contact.first_name.contains(&search) {
            show_contact(contact);
        } else if contact.last_name.contains(&search) {
            show_contact(contact);
        } else if contact.phone.contains(&search) {
            show_contact(contact);
        } else if contact.email.contains(&search) {
            show_contact(contact);
        }
    }
}

fn show_contact(contact: &Contact) {
    println!("\n");
    println!("Nom : {0}", contact.first_name);
    println!("Prenom : {0}", contact.last_name);
    println!("Télphone : {0}", contact.phone);
    println!("Email : {0}", contact.email);
}

fn delete_contact() {
    println!("Veuillez entrez l'id du contact a supprimer");
    let mut contacts = CONTACTS.lock().unwrap();
    for (index, contact) in contacts.iter().enumerate() {
        let id = index + 1;
        println!("Id: {0} {1} {2}", id, contact.first_name, contact.last_name)
    }
    let mut choice = String::new();
    print!(">");
    io::stdout().flush().expect("Impossible de vider stdout");
    io::stdin()
        .read_line(&mut choice)
        .expect("Une erreur est survenue");
    let choice: usize = choice.trim().parse().expect("Error");
    let choice = choice - 1;
    contacts.remove(choice.try_into().unwrap());
}
