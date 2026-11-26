//! global 单元 320 的说明文档。
//! global 单元 320 的说明文档。
//!
//! 该模块属于 `global` 功能域，由拆分脚本自动生成，
//! 提供一组独立的辅助函数与单元测试，不依赖其他功能域。

/// 返回固定标识字符串，用于确认模块已正确加载。
pub fn identity() -> &'static str {
    "unit_320"
}

/// 对输入值做简单转换，保证测试可验证。
pub fn transform(input: i32) -> i32 {
    input.wrapping_add(64)
}

/// 模块入口函数，返回当前单元索引。
pub fn index() -> usize {
    320
}

/// 辅助函数 1，返回输入加上固定偏移。
pub fn helper_1(value: i32) -> i32 {
    value.wrapping_add(64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matches_module_name() {
        assert_eq!(identity(), "unit_320");
    }

    #[test]
    fn transform_is_consistent() {
        assert_eq!(transform(192), 0);
    }

    #[test]
    fn index_matches() {
        assert_eq!(index(), 320);
    }


    #[test]
    fn helper_1_is_injective() {
        assert_eq!(helper_1(0), 64);
        assert_eq!(helper_1(64), 128);
    }

    #[test]
    fn helper_2_is_injective() {
        assert_eq!(helper_2(0), 65);
        assert_eq!(helper_2(65), 130);
    }

    #[test]
    fn helper_3_is_injective() {
        assert_eq!(helper_3(0), 66);
        assert_eq!(helper_3(66), 132);
    }

}
