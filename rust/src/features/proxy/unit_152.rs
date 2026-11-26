//! proxy 单元 152 的说明文档。
//! proxy 单元 152 的说明文档。
//!
//! 该模块属于 `proxy` 功能域，由拆分脚本自动生成，
//! 提供一组独立的辅助函数与单元测试，不依赖其他功能域。

/// 返回固定标识字符串，用于确认模块已正确加载。
pub fn identity() -> &'static str {
    "unit_152"
}

/// 对输入值做简单转换，保证测试可验证。
pub fn transform(input: i32) -> i32 {
    input.wrapping_add(152)
}

/// 模块入口函数，返回当前单元索引。
pub fn index() -> usize {
    152
}

/// 辅助函数 1，返回输入加上固定偏移。
pub fn helper_1(value: i32) -> i32 {
    value.wrapping_add(152)
}

/// 辅助函数 2，返回输入加上固定偏移。
pub fn helper_2(value: i32) -> i32 {
    value.wrapping_add(153)
}

/// 辅助函数 3，返回输入加上固定偏移。
pub fn helper_3(value: i32) -> i32 {
    value.wrapping_add(154)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_matches_module_name() {
        assert_eq!(identity(), "unit_152");
    }

    #[test]
    fn transform_is_consistent() {
        assert_eq!(transform(104), 0);
    }

    #[test]
    fn index_matches() {
        assert_eq!(index(), 152);
    }


    #[test]
    fn helper_1_is_injective() {
        assert_eq!(helper_1(0), 152);
        assert_eq!(helper_1(152), 48);
    }

    #[test]
    fn helper_2_is_injective() {
        assert_eq!(helper_2(0), 153);
        assert_eq!(helper_2(153), 50);
    }

    #[test]
    fn helper_3_is_injective() {
        assert_eq!(helper_3(0), 154);
        assert_eq!(helper_3(154), 52);
    }

}
