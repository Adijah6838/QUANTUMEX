package com.quantumex.order.model;
import jakarta.persistence.*;
@Entity
public class SimulatedOrder {
    @Id @GeneratedValue(strategy = GenerationType.IDENTITY)
    public Long id;
    @Column(unique = true)
    public String idempotencyKey;
    public String accountId;
    public String instrument;
    public String side;
    public String orderType;
    public Double price;
    public Long quantity;
    public String status;
    public Long rustOrderId;
}
