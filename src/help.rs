pub fn help_manual_gamemode() -> String {
    "
    RustIndustrix
    A CLI business management game written in Rust.
    © Exail, Sofiane NISAR - 2025 - 2026

    Usage :
    Command ([option(s)...])

    Commands available :
        Help (h)
            Will show this help guide
        
        Display (d)
            Will display all KPIs

        ProspectCustomer (pc)
            Will make a free Commercial prospect clients
            Output : 1 Customer (without order)
            Time : 1 month

        SellToCustomer (stc) <ID: int>
            Will make a free Commercial sell an Order to the Customer whose ID matches the one specified
            Input : The Customer without Order
            Output : The Customer with an order (quantity between 1 to 10 Products, with a delivery time of 6 to 24 months)
            Time : 1 month
            May fail if : The ID specified by user doesn't match any Customer's ID

        DeliverToCustomer (dtc) <ID: int>
            Will make a free Commercial deliver an Order to the Customer whose ID matches the one specified
            Input : The Customer with an Order
                    Number of Products asked by Customer
            Output : Money (4000*quantity)
            Time : 1 month
            May fail if : time_of_order + delivery_time > today
                          Not enough Products
                          The ID specified by user doesn't match any Customer's ID

        ProspectSupplier (ps)
            Will make a free PurchasingManager prospect a Supplier
            Output : 1 Supplier (with 10 Components)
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

pub fn help_automatic_gamemode() -> String {
    "
    RustIndustrix
    A CLI business management game written in Rust.
    © Exail, Sofiane NISAR - 2025-2026

    Usage :
    Command ([option(s)...] priority: int)

    Commands available :
        Help (h)
            Will show this help guide
        
        Display (d)
            Will display all KPIs

        ProductionIncreaseComponents (pic) <1 <= quantity: int> <priority: int>
            Will make PurchasingManagers prospect Suppliers and buy <quantity> from them
            Input : 70*<quantity> money
            Output : <max(quantity)> Components
            Time : until goal is reached or failed
            May stop/fail if : Not enough storage
                               Not enough money

        ProductionIncreaseProducts (pip) <1 <= quantity: int> <priority: int>
            Will make ProductionAgents produce <quantity> Products
            Input : <6*quantity> Components
            Output : <max(quantity)> Products
            Time : until goal is reached or failed
            May stop/fail if : Not enough storage
                            Not enough components

        CommercialIncreaseOrders (cio) <1 <= Products_to_deliver: int> <priority: int>
            Will make Commercials prospect Customers and sell them Orders until sum of all Products wanted by Customers is equal to <Products_to_deliver>
            Input : Customers without Order
            Output : Customers with Order
            Time : until goal is reached or failed
            May stop/fail if : All existing Customers have an on-going Order 

        CommercialFocusOrders (cfo) <priority: int>
            Will make Commercials complete all Orders
            Input : Customers with Order
            Output : Money
            Time : until goal is reached or failed
            May stop/fail if : All existing Customers don't have any on-going Orders
                            No Customers
                            Not enough Products available

        IncreaseStorageResources (isr) <priority: int>
            Will make OfficeManagers and HumanResources rent and furnish a Storage Building (and hire a LogisticsAgent to work in it if all LAs are already assigned to a Storage) 
            Input : (200+100) money
            Output : 1 Storage (+ 1 LogisticsAgent)
            Time : until goal is reached or failed
            May stop/fail if : Not enough money to furnish a Storage Building
                            Not enough money to rent a Storage Building

        IncreaseProductionResources (ipr) <priority: int>
            Will make OfficeManagers and HumanResources rent and furnish a Workshop Building (and hire a ProductionAgent to work in it if all PAs are already assigned to a Workshop) 
            Input : (200+800) money
            Output : 1 Workshop (+ 1 ProductionAgent)
            Time : until goal is reached or failed
            May stop/fail if : Not enough money to furnish a Workshop Building
                            Not enough money to rent a Workshop Building

        IncreaseJobResources (ijr) <job: 'PurchasingManager'/'LogisticsAgent'/'ProductionAgent'/'QualityManager'/'HumanResources'/'OfficeManager'/'Commercial'/'MarketingManager'> <priority: int>
            Will make HumanResources hire a Worker of the job wanted (and rent/furnish an appropriate Building if all Buildings are full) 
            Input : money
            Output : 1 Worker (+ 1 Building)
            Time : until goal is reached or failed
            May stop/fail if : Not enough money to furnish an appropriate Building
                            Not enough money to rent an appropriate Building

        Exit
            Will exit the game (all progress will be lost).
    "
    .to_string()
}