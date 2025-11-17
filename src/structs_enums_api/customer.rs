use std::fmt;



#[derive(Debug, Clone)]
pub struct Customer {
    pub id: usize,
    pub order: Option<Order>, // a client can have either no order or one order
}

//1 seul type de compo
#[derive(Debug, Clone)]
pub struct Order {
    pub quantity: usize,
    pub start_time: usize,
    pub deadline: usize,
    pub price: usize,
}



// API ------------------------------------------------------
impl Customer {
    pub fn new(id:usize) -> Customer {
        Customer {
            id,
            order: None,
        }
    }
    pub fn new_order(&mut self, quantity: usize, start_time: usize, deadline: usize, price: usize) {
        self.order = Some(Order {
            quantity,
            start_time,
            deadline,
            price,
        });
    }
    pub fn show(&self) {
        println!("{}", &self);
    }
}

impl Order {
    pub fn new(quantity: usize, start_time: usize, deadline: usize, price: usize) -> Order {
        Order {
            quantity,
            start_time,
            deadline,
            price,
        }
    }
    pub fn show(&self) {
        println!("{}", &self)
    }
}



// Display ------------------------------------------------------
impl fmt::Display for Order {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "This order contains {} products, started month {}, to be delivered in {} months, and costs {} euros", self.quantity, self.start_time, self.deadline, self.price)
    }
}

impl fmt::Display for Customer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = write!(f, "Customer #{}, current order:\n", self.id);
        match &self.order{
            Some(a) => write!(f, "Quantity:{}, start time:{}, deadline:{}, price:{}", a.quantity, a.start_time, a.deadline, a.price),
            None => write!(f, "No order")
        }
    }
}