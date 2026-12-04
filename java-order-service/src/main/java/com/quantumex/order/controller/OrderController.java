package com.quantumex.order.controller;
import com.quantumex.order.model.SimulatedOrder;
import com.quantumex.order.service.OrderService;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;
@RestController
@RequestMapping("/api/orders")
public class OrderController {
    private final OrderService orderService;
    public OrderController(OrderService orderService) {
        this.orderService = orderService;
    }
    @PostMapping
    public ResponseEntity<?> submitOrder(@RequestHeader("Idempotency-Key") String idempotencyKey, @RequestBody SimulatedOrder order) {
        try {
            return ResponseEntity.ok(orderService.submitOrder(idempotencyKey, order));
        } catch (Exception e) {
            return ResponseEntity.badRequest().body(e.getMessage());
        }
    }
}
