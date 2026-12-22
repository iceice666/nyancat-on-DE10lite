use chumsky::error::Rich;

use crate::backend::{
    Diag,
    hir::{Expr, ExprKind, GlobalId, Program, for_each_child},
};

/// 第 i 個全域變數的初始值裡，只要出現 `Global(j)` 且 `j >= i` 就報錯。
pub fn check_global_init_order(program: &Program<'_>) -> Vec<Diag> {
    fn walk(expr: &Expr, current: GlobalId, errors: &mut Vec<Diag>) {
        if let ExprKind::Global(target) = &expr.kind {
            let target = *target;
            if target == current {
                errors.push(Rich::custom(expr.span, "cannot self-reference"));
            } else if target > current {
                errors.push(Rich::custom(expr.span, "cannot forward-reference"));
            }
        }
        for_each_child(expr, |child| walk(child, current, errors));
    }
    let mut errors = Vec::new();
    for (i, def) in program.globals.iter().enumerate() {
        let current = GlobalId(i as u32);
        walk(&def.init, current, &mut errors);
    }
    errors
}

/// 遍歷所有Expr，如果發現有將extern當作值傳遞的就報錯。
pub fn check_extern_pass_as_value(program: &Program<'_>) -> Vec<Diag> {
    fn is_extern(expr: &Expr) -> bool {
        matches!(expr.kind, ExprKind::Extern(_))
    }

    fn walk(expr: &Expr, errors: &mut Vec<Diag>) {
        if let ExprKind::Call(callee, args) = &expr.kind
            && is_extern(callee)
        {
            for arg in args {
                walk(arg, errors);
            }
        } else {
            for_each_child(expr, |child| walk(child, errors));
        }

        if matches!(&expr.kind, ExprKind::Extern(_)) {
            errors.push(Rich::custom(
                expr.span,
                "cannot use extern function as value",
            ));
        }
    }
    let mut errors = Vec::new();
    for def in program.globals.iter() {
        walk(&def.init, &mut errors);
    }
    for def in program.funcs.iter() {
        walk(&def.body, &mut errors);
    }
    errors
}

const MAX_PARAMS: usize = 255;
/// 遍歷所有函式、extern、`lambda`、named let 的定義，如果有參數數量大於 255 的就報錯。
/// 呼叫 closure 時不知道它有幾個參數，所以另外檢查給了幾個；
/// 其他的呼叫在定義的地方、或檢查參數個數時就報過了，不重複報。
pub fn check_params_count(program: &Program<'_>) -> Vec<Diag> {
    fn walk(program: &Program<'_>, expr: &Expr, errors: &mut Vec<Diag>) {
        match &expr.kind {
            ExprKind::Lambda(lambda) if lambda.params.len() > MAX_PARAMS => {
                errors.push(Rich::custom(
                    expr.span,
                    format!("lambda has more than {MAX_PARAMS} parameters"),
                ));
            }
            ExprKind::LetRec(name, lambda, _) if lambda.params.len() > MAX_PARAMS => {
                errors.push(Rich::custom(
                    expr.span,
                    format!(
                        "named let `{}` has more than {MAX_PARAMS} parameters",
                        program.locals[name.idx()].name
                    ),
                ));
            }
            ExprKind::Call(callee, args) if args.len() > MAX_PARAMS => {
                let known = match callee.kind {
                    ExprKind::Func(_) | ExprKind::Extern(_) => true,
                    ExprKind::Local(id) => program.locals[id.idx()].is_named_let,
                    _ => false,
                };
                if !known {
                    errors.push(Rich::custom(
                        expr.span,
                        format!("call has more than {MAX_PARAMS} arguments"),
                    ));
                }
            }
            _ => {}
        }
        for_each_child(expr, |child| walk(program, child, errors));
    }

    let mut errors = Vec::new();
    for func in &program.funcs {
        if func.params.len() > MAX_PARAMS {
            errors.push(Rich::custom(
                func.span,
                format!(
                    "function `{}` has more than {MAX_PARAMS} parameters",
                    func.name
                ),
            ));
        }
        walk(program, &func.body, &mut errors);
    }
    for ext in &program.externs {
        if ext.arity > MAX_PARAMS {
            errors.push(Rich::custom(
                ext.span,
                format!(
                    "extern `{}` has more than {MAX_PARAMS} parameters",
                    ext.name
                ),
            ));
        }
    }
    for global in &program.globals {
        walk(program, &global.init, &mut errors);
    }

    errors
}

/// 起始程式用 0 個參數呼叫 `main`，所以 `main` 有參數時報錯。
pub fn check_main_params(program: &Program<'_>) -> Vec<Diag> {
    program
        .funcs
        .iter()
        .filter(|func| func.name == "main" && !func.params.is_empty())
        .map(|func| Rich::custom(func.span, "`main` cannot have parameters"))
        .collect()
}

pub fn semantic_checks<'src>(prog: &Program<'src>, diags: &mut Vec<Diag>) {
    diags.extend(check_global_init_order(prog));
    diags.extend(check_params_count(prog));
    diags.extend(check_extern_pass_as_value(prog));
    diags.extend(check_main_params(prog));
}
