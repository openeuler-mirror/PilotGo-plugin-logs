//! metrics 单元 482 的说明文档。
//! metrics 单元 482 的说明文档。
//! metrics 单元 482 的说明文档。
//! metrics 单元 482 的说明文档。
//!
//! 该模块属于 `metrics` 功能域，由拆分脚本自动生成，
//! 提供一组独立的辅助函数与单元测试，不依赖其他功能域。

/// 返回固定标识字符串，用于确认模块已正确加载。
pub fn identity() -> &'static str {
    "unit_482"
}

/// 对输入值做简单转换，保证测试可验证。
pub fn transform(input: i32) -> i32 {
    input.wrapping_add(226)
}

/// 模块入口函数，返回当前单元索引。
pub fn index() -> usize {
    482
}

/// 辅助函数 1，返回输入加上固定偏移。
pub fn helper_1(value: i32) -> i32 {
    value.wrapping_add(226)
}

/// 辅助函数 2，返回输入加上固定偏移。
pub fn helper_2(value: i32) -> i32 {
    value.wrapping_add(227)
}

/// 辅助函数 3，返回输入加上固定偏移。
pub fn helper_3(value: i32) -> i32 {
    value.wrapping_add(228)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matches_module_name() {
        assert_eq!(identity(), "unit_482");
    }

    #[test]
    fn transform_is_consistent() {
        assert_eq!(transform(30), 0);
    }

    #[test]
    fn index_matches() {
        assert_eq!(index(), 482);
    }


    #[test]
    fn helper_1_is_injective() {
        assert_eq!(helper_1(0), 226);
        assert_eq!(helper_1(226), 196);
    }

    #[test]
    fn helper_2_is_injective() {
        assert_eq!(helper_2(0), 227);
        assert_eq!(helper_2(227), 198);
    }

    #[test]
    fn helper_3_is_injective() {
        assert_eq!(helper_3(0), 228);
        assert_eq!(helper_3(228), 200);
    }

}
