package com.quantumex.order;
import com.quantumex.order.model.Account;
import com.quantumex.order.repo.AccountRepo;
import org.springframework.boot.CommandLineRunner;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.context.annotation.Bean;
@SpringBootApplication
public class OrderServiceApplication {
    public static void main(String[] args) {
        SpringApplication.run(OrderServiceApplication.class, args);
    }
    @Bean
    CommandLineRunner init(AccountRepo repo) {
        return args -> {
            Account a = new Account();
            a.id = "acc-1";
            repo.save(a);
        };
    }
}
