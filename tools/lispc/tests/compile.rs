//! 整個編譯的入口 `lispc::compile`：檢查 `main` 的部分。
//!
//! 找 `main` 的程式在 `lispc::compile` 裡，`lower_to_hir` 不做，所以不放在 `resolve.rs`。
//! 起始程式用 `call <main>, 0` 呼叫 `main`（docs/lispc/interop.md「需要 OS 配合的事」），
//! 所以 `main` 不能有參數。

/// 編譯應該成功。
#[track_caller]
fn ok(src: &str) {
    if let Err(errs) = lispc::compile("prog", src) {
        panic!("compile errors: {errs:?}\nsource:\n{src}");
    }
}

/// 編譯應該剛好報一個錯。不比訊息的文字和位置。
#[track_caller]
fn one_err(src: &str) {
    match lispc::compile("prog", src) {
        Ok(_) => panic!("expected a compile error; source:\n{src}"),
        Err(errs) => assert_eq!(errs.len(), 1, "errors: {errs:?}\nsource:\n{src}"),
    }
}

#[test]
fn main_without_params_is_ok() {
    ok("(define (f x) x)\n(define (main) (f 1))");
}

#[test]
fn missing_main_is_error() {
    one_err("(define (f x) x)");
}

#[test]
fn main_with_one_param_is_error() {
    one_err("(define (main x) x)");
}

/// 沒有用到的參數也一樣：`call` 的個數和函式的參數個數不同。
#[test]
fn main_with_unused_params_is_error() {
    one_err("(define (f x) x)\n(define (main a b) (f 1))");
}
