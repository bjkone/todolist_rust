fn main() {
    let tache= Tache {
        name: String::from("Apprendre Rust"),
        detail: String::from("Faire des exercices"),
        priorite: Priorite::Haut,
    };

    let tache2= Tache {
        name: String::from("Manger"),
        detail: String::from("Sandwich"),
        priorite: Priorite::Bas,
    };

    let tache3= Tache {
        name: String::from("Sport"),
        detail: String::from("Abdos"),
        priorite: Priorite::Moyen,
    };

    println!("{:?}", tache);

     let mut mylist = TodoList::new();
     mylist.ajoute(tache);
     mylist.ajoute(tache2);
     mylist.ajoute(tache3);
     println!("{:?}", mylist);
     //println!("hello!");
     let haute = mylist.filter_par_priorite(Priorite::Haut);
     println!("{:?}", haute);

     match mylist.supprime(String::from("Manger")) {
        Ok(resultat) => println!("{:?}", resultat),
        Err(e) => println!("Erreur: {}", e),
     }
     
     match mylist.supprime(String::from("Unkown")) {
        Ok(resultat) => println!("{:?}", resultat),
        Err(e) => println!("Erreur: {}", e),
     }

     
}

#[derive(Debug)]
struct Tache {
    name: String,
    detail: String,
    priorite: Priorite,
}

#[derive(Debug, PartialEq)]
enum Priorite {
    Bas,
    Moyen,
    Haut,
}

#[derive(Debug)]
struct TodoList {
    list: Vec<Tache>
}

impl TodoList {
    fn new() -> TodoList {
        TodoList { list: Vec::new() }
    }

    fn ajoute(&mut self, tache: Tache) {
        self.list.push(tache);
    }

    fn filter_par_priorite(&self, priorite: Priorite) -> Vec<&Tache> {
        self.list.iter().filter(|x| x.priorite == priorite).collect()
    }

    fn supprime(&mut self, name: String) -> Result<(), String> {

        if !self.list.iter().any(|x| x.name == name) {
            return Err(String::from("la tâche n'existe pas"));
        } else {
            self.list.retain(|x| x.name != name);
            Ok(())
        }
    }
}