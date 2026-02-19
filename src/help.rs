pub fn help() -> String {
    "
    RustIndustrix
    A CLI business management game written in Rust.
    © Exail, Sofiane NISAR - 2025

    Usage :
    Command ([option(s)...])

    Commands available :
        Help (h)
            Will show this help guide
        
        Display (h)
            Will display all KPIs

        ProspectCustomer (pc)
            Will make a free Commercial prospect clients
            Output : 1 Customer (without order)
            Time : 1 month

        SellToCustomer (stc) <ID: int>
            Will make a free Commercial sell an Order to the Customer whose ID matches the one specified
            Input : The Customer without Order
            Output : The customer with an order (quantity between 1 to 0 products, with a delivery time of 6 to 24 months)
            Time : 1 month
            May fail if : The ID specified by user doesn't match any Customer's ID

        DeliverToCustomer (dtc) <ID: int>
            Will make a free Commercial deliver an Order to the Customer whose ID matches the one specified
            Input : The customer with an Order
                    Number of products asked by Customer
            Output : Money (4000*quantity)
            Time : 1 month
            May fail if : time_of_order + delivery_time > today
                          Not enough Products
                          The ID specified by user doesn't match any Customer's ID

        ProspectSupplier (ps)
            Will make a free PurchasingManager prospect a Supplier
            Output : 1 supplier (with 10 Components)
            Time : 1 month

        BuyComponents (bc) <1 <= quantity: int <= 10>
            Will make a free PurchasingManager buy Components from a Supplier
            Input : 1 Supplier with at least <quantity> Components available
            Output : <quantity> Components
            Time : 2 months
            May fail if : No Suppliers with <quantity> Components available

        ProduceProduct (pp)
            Will make a free ProductionAgent produce a Product
            Input : 6 Components
            Output : 1 Product
            Time : 3 months
            May fail if : Not enough Storage to store 1 Product 
                          Not enough Components in Storages

        RentOffice (ro) <BuildingCategory: 'Office'|'o' / 'Workshop'|'w' / 'Storage'|'s'>
            Will make a free OfficeManager rent an <BuildingCategory>
            Input : Money (Office=320/Workshop=200/Storage=200)
            Output : An unfurnished <BuildingCategory>
            Time : 6 months
            May fail if : Not enough money

        FurnishOffice (fo) <BuildingCategory: 'Office'|'o' / 'Workshop'|'w' / 'Storage'|'s'>
            Will make a free OfficeManager furnish a <BuildingCategory>
            Input : Money (Office=800/Workshop=800/Storage=100)
            Output : A furnished <BuildingCategory>
            Time : 1 month
            May fail if : Not enough money
                          All <BuildingCategory> are already furnished
                          No <BuildingCategory> available to furnish

        ProspectProfiles (ppr) <Job: 'ServiceDirector'/'TeamManager'/'PurchasingManager'/'LogisticsAgent'/'ProductionAgent'/'QualityManager'/'HumanResources'/'OfficeManager'/'Commercial'/'MarketingManager'> (<Job>) (<Job>)
            Will make a free HumanResources prospect 1 to 3 <Job> Profile(s) specified
            Output : 1 to 3 <Job> Profile(s)
            Time : 1 month
            May fail if : The specified <Job> Profile does not exist
                          The specified <Job> Profile is misspelled

        HireProfiles (hp) <Job: 'ServiceDirector'/'TeamManager'/'PurchasingManager'/'LogisticsAgent'/'ProductionAgent'/'QualityManager'/'HumanResources'/'OfficeManager'/'Commercial'/'MarketingManager'>
            Will make a free HumanResources hire the <Job> Profile specified
            Input : An existing <Job> Profile
            Output : A new Worker
            Time : 3 months
            May fail if : The specified <Job> Profile does not exist
                          The specified <Job> Profile is misspelled
                          You tried to hire a manager that manages a manager
                          No adequate <BuildingCategory> was available to host that Worker

        NextMonth (n | nm)
            Will end the current month and start the next one

        Exit
            Will exit the game (all progress will be lost).
    "
    .to_string()
}