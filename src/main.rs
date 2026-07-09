fn main() {
    // 模拟一个可能失败的 Result：将字符串解析为整数
    let good_input = "42";
    let bad_input = "hello";

    // 1. 使用 unwrap() ----------
    // 成功时正常工作
    let number_ok = good_input.parse::<i32>().unwrap();
    println!("unwrap 成功: {}", number_ok);

    // 失败时 panic，默认信息不直观
    // let number_err = bad_input.parse::<i32>().unwrap(); 
    // 取消注释后运行会看到：
    // thread 'main' panicked at 'called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit }'

    // 2. 使用 expect() ----------   核心思想：用 expect()只是换了一种死法，真正健壮的代码应该处理错误而不是逃避。
    // 成功时与 unwrap 一样    失败时 panic，附带自定义消息 + 原始错误详情


    /* let number_ok2 = good_input.parse::<i32>().expect("无法将输入解析为 i32");
    println!("expect 成功: {}", number_ok2);
    let number_err2 = bad_input.parse::<i32>()
        .expect(&format!("解析 '{}' 失败", bad_input));  */



    
    // 3. 将 expect 改为 match 处理 Result
    let result = bad_input.parse::<i32>();
    match result {
        Ok(num) => println!("解析成功: {}", num),
        Err(e) => eprintln!("解析 '{}' 失败: {}", bad_input, e), // 只打印错误，不 panic
    }

    // 如果想继续后续逻辑，可以在这里正常执行其他代码
    println!("Result部分程序安全结束，没有 panic");



// Option 示例：从 Vec 中获取元素
let vec = vec![10, 20, 30];
let index = 5; // 超出范围，返回 None

// 使用 match 安全处理
match vec.get(index) {
    Some(value) => println!("获取到值: {}", value),
    None => eprintln!("索引 {} 超出范围，未获取到值", index),
}

// 对比：如果用 unwrap 会导致 panic
// let value = vec.get(index).unwrap(); // 会 panic

println!("Option部分程序安全结束，没有 panic");

}