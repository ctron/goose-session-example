# Goose session example

This should demonstrate how `GooseUserData` can be used to pass along session data. It should verify that the order
of steps is maintained.

In order to prove this, there is a session data `MyUserData`. It has two fields: `created` and `processed`. The idea
is to simulate creation of a thing, processing it exactly once, then dropping it. Each step checks first if the state
of the user data is correct. For example, the `create` step must not have any ID. While the `drop` state must have
an ID in the `processed` field, but none in the `created` field.

## Running

This example can be run by executing the following command:

```bash
cargo run -- -H http://localhost -u 20
```

> [!NOTE]
> Although "localhost" is being used here. No service has to be run. This is a mandatory argument for goose, but not
> used in this example.

## Evaluating

Initially Goose will spawn users. In that phase one should see "Initialize" log messages.

Once it's in the "Maintain" phase, there should be no messages at all. As the state is always correct. If that would
not be the case, there should be "warn" messages. Which would indicate a problem.

Once stopped with <kdb>ctrl-c</kbd>, one should see "Dropping MyUserData" messages. Indicating that the struct is no
longer referenced and memory freed in Rust. This message should not be seen before, because this would mean that there
are sessions which would not have been processed.
