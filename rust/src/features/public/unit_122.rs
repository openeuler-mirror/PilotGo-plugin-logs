//! public 单元 122 的说明文档。
//! public 单元 122 的说明文档。
//! public 单元 122 的说明文档。
//! public 单元 122 的说明文档。
//!
//! 该模块属于 `public` 功能域，由拆分脚本自动生成，
//! 提供一组独立的辅助函数与单元测试，不依赖其他功能域。

/// 返回固定标识字符串，用于确认模块已正确加载。
pub fn identity() -> &'static str {
    "unit_122"
}

/// 对输入值做简单转换，保证测试可验证。
pub fn transform(input: i32) -> i32 {
    input.wrapping_add(122)
}

/// 模块入口函数，返回当前单元索引。
pub fn index() -> usize {
    122
}

/// 辅助函数 1，返回输入加上固定偏移。
pub fn helper_1(value: i32) -> i32 {
    value.wrapping_add(122)
}

/// 辅助函数 2，返回输入加上固定偏移。
pub fn helper_2(value: i32) -> i32 {
    value.wrapping_add(123)
}

/// 辅助函数 3，返回输入加上固定偏移。
pub fn helper_3(value: i32) -> i32 {
    value.wrapping_add(124)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matches_module_name() {
        assert_eq!(identity(), "unit_122");
    }

    #[test]
    fn transform_is_consistent() {
        assert_eq!(transform(134), 0);
    }

    #[test]
    fn index_matches() {
        assert_eq!(index(), 122);
    }


    #[test]
    fn helper_1_is_injective() {
        assert_eq!(helper_1(0), 122);
        assert_eq!(helper_1(122), 244);
    }

    #[test]
    fn helper_2_is_injective() {
        assert_eq!(helper_2(0), 123);
        assert_eq!(helper_2(123), 246);
    }

    #[test]
    fn helper_3_is_injective() {
        assert_eq!(helper_3(0), 124);
        assert_eq!(helper_3(124), 248);
    }

}
