pub fn help() -> String {
    // WIP
    "
    RustIndustrix
    © Sofiane NISAR - November 2025

    Usage :
    Command [option1] [option2]

    Commands available :
        Help
            Show this help guide

        ProspectClients


        SellToCustomer <Customer>


        DeliverToCustomer <Customer>


        ProspectSupplier


        BuyComponents <quantity: int>


        StoreComponents


        StoreProducts


        ProduceProduct


        RentOffice


        FurnishOffice


        ProspectProfiles


        HireProfiles


        Exit
            Exit the game    
    "
    .to_string()
}