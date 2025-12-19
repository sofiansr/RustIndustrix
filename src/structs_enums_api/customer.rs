use std::fmt;
use std::cell::RefCell;


#[derive(Debug, Clone)]
pub struct Customer {
    pub id: usize,
    pub order: RefCell<Option<Order>>, // a client can have either no order or one order
    pub is_first_order: RefCell<bool>,
    pub deadline_exceeded_counter: RefCell<usize>,
    pub no_order_since: RefCell<usize>,
    pub affected: RefCell<bool>
}

impl Customer {
    pub fn _set_order(&self, order: Order) {
        *self.order.borrow_mut() = Some(order);
    }

    pub fn get_order_copy(&self) -> Option<Order> {
        self.order.borrow().clone()
    }

    pub fn clear_order(&self) {
        *self.order.borrow_mut() = None;
    }
}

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
            order: RefCell::new(None),
            is_first_order: RefCell::new(true),
            deadline_exceeded_counter: RefCell::new(0),
            no_order_since: RefCell::new(0),
            affected: RefCell::new(false)
        }
    }
    pub fn new_order(&self, quantity: usize, start_time: usize, deadline: usize, price: usize) {
        *self.order.borrow_mut() = Some(Order {
            quantity,
            start_time,
            deadline,
            price,
        });
    }
    pub fn _show(&self) {
        println!("{}", &self);
    }
}

impl Order {
    pub fn _new(quantity: usize, start_time: usize, deadline: usize, price: usize) -> Order {
        Order {
            quantity,
            start_time,
            deadline,
            price,
        }
    }
    pub fn _show(&self) {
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
        let _ = writeln!(f, "Customer #{}, current order:", self.id);
        match &*self.order.borrow() {
            Some(order) => write!(f, "Quantity:{}, start time:{}, deadline:{}, price:{}", order.quantity, order.start_time, order.deadline, order.price),
            None => write!(f, "No order")
        }
    }
}