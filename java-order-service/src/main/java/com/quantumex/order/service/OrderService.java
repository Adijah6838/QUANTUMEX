package com.quantumex.order.service;

import com.quantumex.order.client.RustEngineClient;
import com.quantumex.order.model.Account;
import com.quantumex.order.model.SimulatedOrder;
import com.quantumex.order.repo.AccountRepo;
import com.quantumex.order.repo.OrderRepo;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.util.HashMap;
import java.util.Map;
import java.util.Optional;

@Service
public class OrderService {
    private final AccountRepo accountRepo;
    private final OrderRepo orderRepo;
    private final RustEngineClient rustEngineClient;

    public OrderService(AccountRepo accountRepo, OrderRepo orderRepo, RustEngineClient rustEngineClient) {
        this.accountRepo = accountRepo;
        this.orderRepo = orderRepo;
        this.rustEngineClient = rustEngineClient;
    }

    @Transactional
    public SimulatedOrder submitOrder(String idempotencyKey, SimulatedOrder req) {
        Optional<SimulatedOrder> existing = orderRepo.findByIdempotencyKey(idempotencyKey);
        if (existing.isPresent()) return existing.get();

        Account account = accountRepo.findById(req.accountId).orElseThrow();
        if (!"ACTIVE".equals(account.status)) throw new RuntimeException("Account disabled");
        
        double cost = req.price != null ? req.price * req.quantity : req.quantity * 100.0;
        if (account.availableBalance < cost) throw new RuntimeException("Insufficient funds");

        account.availableBalance -= cost;
        account.reservedBalance += cost;
        accountRepo.save(account);

        req.idempotencyKey = idempotencyKey;
        req.status = "PENDING";
        req = orderRepo.save(req);

        try {
            Map<String, Object> rustReq = new HashMap<>();
            rustReq.put("instrument", req.instrument);
            rustReq.put("side", req.side);
            rustReq.put("order_type", req.orderType);
            // FIX: Convert Double price to Long for Rust i64
            rustReq.put("price", req.price != null ? req.price.longValue() : null);
            rustReq.put("quantity", req.quantity);

            Map<String, Object> rustRes = rustEngineClient.submitOrder(rustReq);
            Map<String, Object> orderRes = (Map<String, Object>) rustRes.get("order");
            
            req.rustOrderId = Long.valueOf(orderRes.get("id").toString());
            req.status = orderRes.get("status").toString();
            orderRepo.save(req);

            account.reservedBalance -= cost;
            account.availableBalance += cost;
            accountRepo.save(account);

            return req;
        } catch (Exception e) {
            account.reservedBalance -= cost;
            account.availableBalance += cost;
            accountRepo.save(account);
            req.status = "REJECTED";
            orderRepo.save(req);
            throw new RuntimeException("Engine execution failed: " + e.getMessage());
        }
    }
}