use std::fmt;



#[derive(Debug, Clone)]
pub struct Customer{
    pub id: usize,
    // orders: Vec<Order>,
    pub order: Option<Order>,   // a client can have either no order or one order
}

//1 seul type de compo
#[derive(Debug, Clone)]
pub struct Order{
    pub quantity: usize,
    // components: MaterialType, // components needed for the product XX
    // suppliers: Supplier, // which we buy to the suppliers XX
    pub start_time: usize,
    pub deadline: usize,
    pub price: usize,
    // ref vers client ? et supprimer orders de customer ?
}



// API ------------------------------------------------------
impl Customer{
    pub fn new(id:usize) -> Customer{
        Customer{
            id,
            order: None, // could be empty
        }
    }
    pub fn new_order(&mut self, quantity: usize, start_time: usize, deadline: usize, price: usize){
        self.order = Some(Order{
            quantity,
            start_time,
            deadline,
            price,
        });
    }
    pub fn show(&self){
        println!("{}", &self);
    }
}

impl Order{
    pub fn new(quantity: usize, start_time: usize, deadline: usize, price: usize) -> Order{
        Order{
            quantity,
            start_time,
            deadline,
            price,
        }
    }
    pub fn show(&self){
        println!("{}", &self)
    }
}



// Display ------------------------------------------------------
impl fmt::Display for Order{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Cette commande contient {} produits, démarrée le {} mois, à rendre dans {} mois, et coûte {} euros", self.quantity, self.start_time, self.deadline, self.price)
    }
}

impl fmt::Display for Customer{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        /*
        write!(f, "Client n°{}, liste de commandes :", self.id);
        for element in &self.orders{
            write!(f, "\n{}", element);
        }
        write!(f, "\nListe de commande terminée")
        */
        //write!(f, "test {}", self.id)
        let _ = write!(f, "Client n°{}, commande actuelle: \n", self.id);
        match &self.order{
            Some(a) => write!(f, "Quantité:{}, date de début:{}, deadline:{}, prix:{}", a.quantity, a.start_time, a.deadline, a.price),
            None => write!(f, "Pas de commande")
        }
        // write!(f, "Quantité:{}, date de début:{}, deadline:{}, prix:{}", self.order.as_ref().unwrap().quantity, self.order.as_ref().unwrap().start_time, self.order.as_ref().unwrap().deadline, self.order.as_ref().unwrap().price)
    }
}