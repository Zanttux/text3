# Checkout flow

Design note for the order service.

```mermaid
sequenceDiagram
    actor Customer
    participant Shop
    participant Payments
    participant Stock
    Customer->>Shop: Place order
    Shop->>Stock: Reserve items
    loop Up to 3 tries
        Shop->>Payments: Charge card
        Payments-->>Shop: Result
    end
    alt Accepted
        Shop-->>Customer: Order confirmed
    else Declined
        Shop->>Stock: Release items
        Shop-->>Customer: Try another card
    end
```

## Order states

```mermaid
flowchart LR
    A[Cart] --> B{In stock?}
    B -- yes --> C[Paid]
    B -- no --> D[Back order]
    D --> C
    C --> E([Shipped])
```

| State      | Customer sees    | Refund |
|------------|------------------|--------|
| Paid       | Order confirmed  | full   |
| Back order | Expected date    | full   |
| Shipped    | Tracking number  | return |
