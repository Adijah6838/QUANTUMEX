package com.quantumex.order.client;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;
import org.springframework.web.reactive.function.client.WebClient;
import java.util.Map;
@Component
public class RustEngineClient {
    private final WebClient webClient;
    public RustEngineClient(@Value("${quantumex.rust-engine.url}") String baseUrl) {
        this.webClient = WebClient.builder().baseUrl(baseUrl).build();
    }
    public Map<String, Object> submitOrder(Map<String, Object> request) {
        return webClient.post().uri("/orders").bodyValue(request).retrieve().bodyToMono(Map.class).block();
    }
}
