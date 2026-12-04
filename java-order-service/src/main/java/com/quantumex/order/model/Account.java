package com.quantumex.order.model;
import jakarta.persistence.*;
@Entity
public class Account {
    @Id public String id;
    public String status = "ACTIVE";
    public double totalBalance = 10000.0;
    public double availableBalance = 10000.0;
    public double reservedBalance = 0.0;
}
