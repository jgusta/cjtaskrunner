#[test]
fn rejects_parameterized_tasks_in_await() {
    let err = parse_task_file(
        "dev:\n  @await server\nserver (PORT):\n  @echo $PORT\n",
        Path::new("cjtasks"),
    )
    .expect_err("parameterized awaited task should fail");

    assert!(err
        .to_string()
        .contains("awaited task 'server' requires arguments"));
}
