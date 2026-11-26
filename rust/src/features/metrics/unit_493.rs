//! metrics 单元 493 的说明文档。
//! metrics 单元 493 的说明文档。
//! metrics 单元 493 的说明文档。
//!
//! 该模块属于 `metrics` 功能域，由拆分脚本自动生成，
//! 提供一组独立的辅助函数与单元测试，不依赖其他功能域。

/// 返回固定标识字符串，用于确认模块已正确加载。
pub fn identity() -> &'static str {
    "unit_493"
}

/// 对输入值做简单转换，保证测试可验证。
pub fn transform(input: i32) -> i32 {
    input.wrapping_add(237)
}

/// 模块入口函数，返回当前单元索引。
pub fn index() -> usize {
    493
}

/// 辅助函数 1，返回输入加上固定偏移。
pub fn helper_1(value: i32) -> i32 {
    value.wrapping_add(237)
}

/// 辅助函数 2，返回输入加上固定偏移。
pub fn helper_2(value: i32) -> i32 {
    value.wrapping_add(238)
}

/// 辅助函数 3，返回输入加上固定偏移。
pub fn helper_3(value: i32) -> i32 {
    value.wrapping_add(239)
}

/// 辅助函数 4，返回输入加上固定偏移。
pub fn helper_4(value: i32) -> i32 {
    value.wrapping_add(240)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matches_module_name() {
        assert_eq!(identity(), "unit_493");
    }

    #[test]
    fn transform_is_consistent() {
        assert_eq!(transform(19), 0);
    }

    #[test]
    fn index_matches() {
        assert_eq!(index(), 493);
    }


    #[test]
    fn helper_1_is_injective() {
        assert_eq!(helper_1(0), 237);
        assert_eq!(helper_1(237), 218);
    }

    #[test]
    fn helper_2_is_injective() {
        assert_eq!(helper_2(0), 238);
        assert_eq!(helper_2(238), 220);
    }

}
