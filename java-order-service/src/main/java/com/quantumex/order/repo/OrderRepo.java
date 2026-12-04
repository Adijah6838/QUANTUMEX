package com.quantumex.order.repo;
import com.quantumex.order.model.SimulatedOrder;
import org.springframework.data.jpa.repository.JpaRepository;
import java.util.Optional;
public interface OrderRepo extends JpaRepository<SimulatedOrder, Long> {
    Optional<SimulatedOrder> findByIdempotencyKey(String idempotencyKey);
}
