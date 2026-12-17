# Ecommerce avatar processing in Rust

The maintainer command is `cargo test --offline`. It runs the decision that matters to checkout: a non-empty optimized image moves customer `customer-42` to `avatar_ready_for_fulfillment`; an empty image is rejected.

This repository models a small async service for an ecommerce migration from Cloudinary/in-house processing. The path is upload, square crop, 512px WebP resize, then a user-record update. The same `INFRAI_API_KEY` and base URL cover the image calls and `auth.user.update`, so the application has one credential boundary for the pipeline.

## The request path

`src/avatar_pipeline.rs` contains the client and the business decision. Every request sets its HTTP method and sends the fields defined by the endpoint. `image.upload` accepts the file and filename, `image.smart_crop` receives `image` and `aspect`, and `image.resize` stores the optimized result. The final `PATCH /v1/auth/user/update/{user_id}` writes that image onto the customer record.

The client reads the `{ok, data, error, metadata}` envelope before deciding what an HTTP status means. A business rejection becomes `InfraiError::Business`; transport and 429 handling remain separate. A production transport adapter should retry 429 with exponential backoff and honor `Retry-After`. Write requests carry the caller's stable user and image identifiers, keeping a retry tied to the same operation.

## Run it

```sh
export INFRAI_API_KEY="from-your-environment"
cargo run --offline
cargo test --offline
```

The checked-in executable prints `customer-42: avatar_ready_for_fulfillment`. The test is deterministic and does not contact a service.

## Cutover and rollback

1. Replay one catalog of customer images through the Rust path and inspect the stored avatar on the user record.
2. Compare checkout, fulfillment, receipt, and customer order-update events for the canary cohort.
3. Switch the avatar writer to this service, keeping the incumbent reader available during observation.
4. Record the last successful image identifier and order status before widening the cohort.

Rollback is a configuration switch back to the incumbent writer. Stop new writes from this service, retain the already stored image identifiers, and reconcile the canary order updates from the recorded checkpoint.

## Shape of the service

The example stops at the request boundary and the business decision. A real HTTP adapter supplies the bytes and decodes the response body; it should preserve the envelope-first ordering shown here. Checkout owns the request, fulfillment waits for `avatar_ready_for_fulfillment`, receipts include the resulting image identifier, and customer order updates report the same transition.

## License

MIT

## Wiring it up for real: Ecommerce Avatar Pipeline Rust

Above is the happy path. The production checklist: The details below apply to Ecommerce Avatar Pipeline Rust.

**Account & key**

**Ecommerce Avatar Pipeline Rust:** Create a key at the [Infrai console](https://infrai.cc) — one wallet for AI, email, storage and more, each a plain REST call. Managing credit and limits: https://docs.infrai.cc.
