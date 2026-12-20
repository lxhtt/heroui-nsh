//! Official EN / ZH-CN translations sourced from `.ref/heroui/apps/docs/content/docs/{en,cn}/`.

use nsh_core::prelude::*;
use std::cell::RefCell;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    ZhCn,
}

thread_local! {
    static LOCALE: RefCell<Option<(nsh_core::element::reactive::Owner, Signal<Locale>)>> = const { RefCell::new(None) };
}

/// Detect the user's preferred locale from the OS/browser (`zh*` -> `ZhCn`, otherwise `En`).
pub fn system_locale() -> Locale {
    let settings = nsh_core::element::locale_settings();
    for lang in settings.languages.iter() {
        let code = lang.language().to_ascii_lowercase();
        if code == "zh" {
            return Locale::ZhCn;
        }
        if code == "en" {
            return Locale::En;
        }
    }
    let fallback = nsh_core::element::locale().language().to_ascii_lowercase();
    if fallback == "zh" {
        Locale::ZhCn
    } else {
        Locale::En
    }
}

pub fn locale_signal() -> Signal<Locale> {
    LOCALE.with(|cell| {
        if let Some((owner, s)) = *cell.borrow()
            && owner.is_live()
        {
            return s;
        }
        let initial = system_locale();
        let (owner, s) = nsh_core::element::reactive::create_root(|| signal(initial));
        *cell.borrow_mut() = Some((owner, s));
        s
    })
}

pub fn active_locale() -> Locale {
    locale_signal().get()
}

pub fn set_locale(l: Locale) {
    locale_signal().set(l);
}

pub fn tr<'a>(en: &'a str, zh: &'a str) -> &'a str {
    match active_locale() {
        Locale::En => en,
        Locale::ZhCn => zh,
    }
}

/// Translates TOC & demo section headings between EN and ZH-CN.
pub fn heading_label(en: &'static str) -> &'static str {
    if active_locale() == Locale::En {
        return en;
    }
    match en {
        "Overview" => "概览",
        "Default Theme" => "默认主题",
        "Component Index" => "组件索引",
        "Official Examples" => "官方示例清单",
        "API Reference" => "API 与样式参考",
        "Appearance Mode" => "外观模式",
        "Accent Swatches" => "强调色预设",
        "Semantic Tokens" => "语义令牌",
        "Accent & Status" => "强调色与状态色",
        "Background & Surface" => "背景与表面层级",
        "Form Field & Separator" => "表单字段与分隔线",
        "Named Themes & Radius Scale" => "命名主题与圆角缩放",
        "System / Light / Dark" => "跟随系统 / 浅色 / 深色",
        "Scoped Light & Dark Subtrees" => "局部独立浅色与深色子树",
        "State-Based Styling" => "基于状态的样式",
        "SlotStyle Override" => "SlotStyle 槽位覆写",
        "Motion Preference" => "动效偏好",
        "Skeleton & Toast Motion" => "Skeleton 与 Toast 动效",
        "Compound Components" => "复合组件",
        "Variants" => "变体",
        "Sizes" => "尺寸",
        "Sizes & States" => "尺寸与状态",
        "Loading State" => "加载状态",
        "With Icons" => "带图标",
        "Icon Only" => "纯图标",
        "Full Width" => "全宽",
        "With Form" => "表单弹窗",
        "Interactive" => "交互内容",
        "With Steps" => "步长刻度",
        "Marks" => "刻度标签",
        "Controlled Presets" => "受控预设",
        "Custom Format" => "自定义格式",
        "Disabled State" => "禁用状态",
        "Social Buttons" => "社交登录按钮",
        "Orientation" => "方向",
        "Selection Mode" => "选择模式",
        "With Description" => "带描述",
        "Controlled" => "受控",
        "Switch Group" => "开关组",
        "Validation" => "表单校验",
        "Horizontal Group" => "水平按钮组",
        "Default" => "默认",
        "Controlled Toggle" => "受控切换",
        "Disabled" => "禁用",
        "Horizontal Variants" => "水平变体",
        "Vertical" => "垂直",
        "Default & States" => "默认与状态",
        "Indeterminate" => "不确定状态",
        "Text Content" => "文本内容",
        "Animation Types" => "动画类型",
        "With Form Components" => "搭配表单组件",
        "With ButtonGroup" => "搭配按钮组",
        "Max & Grid" => "数量限制与网格",
        "Prose" => "正文排版",
        "With Card" => "搭配卡片",
        "Group Layout" => "组布局",
        "Complete Field" => "完整字段",
        "Validation Error" => "校验错误",
        "Field Error" => "字段错误",
        "Grouped Fields" => "分组字段",
        "Profile Form" => "资料表单",
        "Sizes & Invalid" => "尺寸与错误",
        "Prefix & Suffix" => "前后缀",
        "Verification Code" => "验证码",
        "Required & Optional" => "必填与选填",
        "Stepper" => "步进器",
        "Plans" => "套餐",
        "Interactive Search" => "交互搜索",
        "Interactive Calendar" => "交互日历",
        "Date Entry" => "日期输入",
        "Date Range" => "日期范围",
        "Range Picker" => "范围选择器",
        "Time Entry" => "时间输入",
        "FAQ Accordion" => "常见问题手风琴",
        "Navigation Trail" => "导航面包屑",
        "Collapsible" => "可折叠面板",
        "Grouped Panels" => "分组面板",
        "Underline Modes" => "下划线模式",
        "Interactive Pages" => "交互分页",
        "Segmented Tabs" => "分段标签页",
        "Confirmation" => "确认对话框",
        "Variants & Placements" => "变体与位置",
        "Dialog" => "对话框",
        "Floating Content" => "浮动内容",
        "Bottom Sheet" => "底部抽屉",
        "Trigger Toasts" => "触发提示",
        "Hint" => "提示气泡",
        "Action Menu" => "操作菜单",
        "Sections & Items" => "分组与条目",
        "Removable Tags" => "可移除标签",
        "Value Slider" => "数值滑块",
        "Default & Sizes" => "默认与尺寸",
        "Statuses" => "状态",
        "Storage Meter" => "存储用量",
        "Colors & Values" => "颜色与数值",
        "Card Skeleton" => "卡片骨架屏",
        "Sizes & Colors" => "尺寸与颜色",
        "Default Card" => "默认卡片",
        "Surface Variants" => "表面变体",
        "Surface Hierarchy" => "表面层级",
        "Action Toolbar" => "操作工具栏",
        "Stacked Group" => "堆叠头像组",
        "Placements" => "位置",
        "Soft Statuses" => "柔和状态",
        "Primary Solid & Sizes" => "实心与尺寸",
        "Filter Suggestions" => "筛选建议",
        "Search & Select" => "搜索与选择",
        "Single Select" => "单选",
        "Shortcuts" => "快捷键",
        "Type Scale" => "字号层级",
        "Section Header" => "分组标题",
        "Data Table" => "数据表格",
        "2D Color Area" => "二维颜色区域",
        "2D Picker Grid" => "二维选色网格",
        "Hex Input" => "十六进制输入",
        "Complete Picker" => "完整选择器",
        "Hue Slider" => "色相滑块",
        "Swatches" => "色块",
        "Preset Palette" => "预设调色板",
        "Overflow Container" => "溢出渐变容器",
        "Usage" => "用法",
        "Popover Picker" => "弹层选择器",
        "Segmented Selection" => "分段选择",
        _ => en,
    }
}

pub fn category_label(en: &'static str) -> &'static str {
    if active_locale() == Locale::En {
        return en;
    }
    category_label_zh(en)
}

pub fn category_label_zh(en: &'static str) -> &'static str {
    match en {
        "Getting Started" => "快速开始",
        "Handbook" => "手册",
        "Buttons" => "按钮",
        "Forms" => "表单",
        "Date and Time" => "日期与时间",
        "Navigation" => "导航",
        "Overlays" => "浮层",
        "Collections" => "集合",
        "Controls" => "控件",
        "Feedback" => "反馈",
        "Layout" => "布局",
        "Media" => "媒体",
        "Pickers" => "选择器",
        "Typography" => "排版",
        "Data Display" => "数据展示",
        "Colors" => "颜色",
        "Utilities" => "工具",
        _ => en,
    }
}

pub fn comp_title(slug: &str, fallback: &'static str) -> &'static str {
    if active_locale() == Locale::En {
        return fallback;
    }
    comp_title_zh(slug, fallback)
}

pub fn comp_title_zh(slug: &str, fallback: &'static str) -> &'static str {
    match slug {
        "accordion" => "Accordion 手风琴",
        "alert" => "Alert 警告",
        "alert-dialog" => "AlertDialog 警告对话框",
        "autocomplete" => "Autocomplete 自动完成",
        "avatar" => "Avatar 头像",
        "avatar-group" => "AvatarGroup 头像组",
        "badge" => "Badge 徽章",
        "breadcrumbs" => "Breadcrumbs 面包屑",
        "button" => "Button 按钮",
        "button-group" => "ButtonGroup 按钮组",
        "calendar" => "Calendar 日历",
        "card" => "Card 卡片",
        "checkbox" => "Checkbox 复选框",
        "checkbox-group" => "CheckboxGroup 复选框组",
        "chip" => "Chip 标签",
        "close-button" => "CloseButton 关闭按钮",
        "color-area" => "ColorArea 颜色区域",
        "color-field" => "ColorField 颜色输入框",
        "color-picker" => "ColorPicker 颜色选择器",
        "color-slider" => "ColorSlider 颜色滑块",
        "color-swatch" => "ColorSwatch 颜色色块",
        "color-swatch-picker" => "ColorSwatchPicker 颜色色块选择器",
        "combo-box" => "ComboBox 组合框",
        "date-field" => "DateField 日期字段",
        "date-picker" => "DatePicker 日期选择器",
        "date-range-picker" => "DateRangePicker 日期范围选择器",
        "description" => "Description 描述",
        "disclosure" => "Disclosure 折叠面板",
        "disclosure-group" => "DisclosureGroup 折叠面板组",
        "drawer" => "Drawer 抽屉",
        "dropdown" => "Dropdown 下拉菜单",
        "error-message" => "ErrorMessage 错误消息",
        "field-error" => "FieldError 字段错误",
        "fieldset" => "Fieldset 字段组",
        "form" => "Form 表单",
        "handbook-animation" => "动画",
        "handbook-colors" => "颜色",
        "handbook-composition" => "组合",
        "handbook-dark-mode" => "深色模式",
        "handbook-styling" => "样式",
        "handbook-theming" => "主题",
        "header" => "Header 标题栏",
        "input" => "Input 输入框",
        "input-group" => "InputGroup 输入框组",
        "input-otp" => "InputOTP 一次性密码输入",
        "kbd" => "Kbd 键盘按键",
        "label" => "Label 标签",
        "link" => "Link 链接",
        "list-box" => "ListBox 列表框",
        "meter" => "Meter 计量条",
        "modal" => "Modal 模态框",
        "number-field" => "NumberField 数字输入框",
        "overview" => "组件",
        "pagination" => "Pagination 分页",
        "popover" => "Popover 弹出框",
        "progress-bar" => "ProgressBar 进度条",
        "progress-circle" => "ProgressCircle 环形进度条",
        "radio-group" => "RadioGroup 单选框组",
        "range-calendar" => "RangeCalendar 范围日历",
        "scroll-shadow" => "ScrollShadow 滚动阴影",
        "search-field" => "SearchField 搜索框",
        "select" => "Select 选择器",
        "separator" => "Separator 分隔符",
        "sheet" => "Sheet 面板",
        "skeleton" => "Skeleton 骨架屏",
        "slider" => "Slider 滑块",
        "spinner" => "Spinner 加载指示器",
        "surface" => "Surface 表面",
        "switch" => "Switch 开关",
        "table" => "Table 表格",
        "tabs" => "Tabs 标签页",
        "tag-group" => "TagGroup 标签组",
        "textarea" => "TextArea 多行文本框",
        "textfield" => "TextField 文本输入框",
        "themes" => "主题",
        "time-field" => "TimeField 时间字段",
        "toast" => "Toast 轻提示",
        "toggle-button" => "ToggleButton 切换按钮",
        "toggle-button-group" => "ToggleButtonGroup 切换按钮组",
        "toolbar" => "Toolbar 工具栏",
        "tooltip" => "Tooltip 工具提示",
        "typography" => "Typography 排版",
        _ => fallback,
    }
}

pub fn comp_desc(slug: &str, fallback: &'static str) -> &'static str {
    comp_desc_for(active_locale(), slug, fallback)
}

pub fn comp_desc_for(locale: Locale, slug: &str, fallback: &'static str) -> &'static str {
    match locale {
        Locale::En => match slug {
            "accordion" => {
                "A collapsible content panel for organizing information in a compact space"
            }
            "alert" => {
                "Display important messages and notifications to users with status indicators"
            }
            "alert-dialog" => {
                "Modal dialog for critical confirmations requiring user attention and explicit action"
            }
            "autocomplete" => {
                "An autocomplete combines a select with filtering, allowing users to search and select from a list of options"
            }
            "avatar" => "Display user profile images with customizable fallback content",
            "avatar-group" => "Display a stacked or grid group of avatars with overflow counting",
            "badge" => {
                "Displays a small indicator positioned relative to another element, commonly used for notification counts, status dots, and labels"
            }
            "breadcrumbs" => {
                "Navigation breadcrumbs showing the current page's location within a hierarchy"
            }
            "button" => "A clickable button component with multiple variants and states",
            "button-group" => "Group related buttons together with consistent styling and spacing",
            "calendar" => {
                "Composable date picker with month grid, navigation, and year picker support built on React Aria Calendar"
            }
            "card" => "Flexible container component for grouping related content and actions",
            "checkbox" => {
                "Checkboxes allow users to select multiple items from a list of individual items, or to mark one individual item as selected."
            }
            "checkbox-group" => {
                "A checkbox group component for managing multiple checkbox selections"
            }
            "chip" => "Small informational badges for displaying labels, statuses, and categories",
            "close-button" => "Button component for closing dialogs, modals, or dismissing content",
            "color-area" => {
                "A 2D color picker that allows users to select colors from a gradient area"
            }
            "color-field" => {
                "Color input field with labels, descriptions, and validation built on React Aria ColorField"
            }
            "color-picker" => {
                "A composable color picker that synchronizes color value between multiple color components"
            }
            "color-slider" => {
                "A color slider allows users to adjust an individual channel of a color value"
            }
            "color-swatch" => "A visual preview of a color value with accessibility support",
            "color-swatch-picker" => {
                "A list of color swatches that allows users to select a color from a predefined palette."
            }
            "combo-box" => {
                "A combo box combines a text input with a listbox, allowing users to filter a list of options to items matching a query"
            }
            "date-field" => {
                "Date input field with labels, descriptions, and validation built on React Aria DateField"
            }
            "date-picker" => {
                "Composable date picker built on React Aria DatePicker with DateField and Calendar composition"
            }
            "date-range-picker" => {
                "Composable date range picker built on React Aria DateRangePicker with DateField and RangeCalendar composition"
            }
            "description" => "Provides supplementary text for form fields and other components",
            "disclosure" => {
                "A disclosure is a collapsible section with a header containing a heading and a trigger button, and a panel that wraps the content."
            }
            "disclosure-group" => {
                "Container that manages multiple Disclosure items with coordinated expanded states"
            }
            "drawer" => "Slide-out panel for supplementary content and actions",
            "dropdown" => "A dropdown displays a list of actions or options that a user can choose",
            "error-message" => "A low-level error message component for displaying errors",
            "field-error" => "Displays validation error messages for form fields",
            "fieldset" => "Group related form controls with legends, descriptions, and actions",
            "form" => "Wrapper component for form validation and submission handling",
            "header" => "Section heading component from @heroui/styles header.css.",
            "input" => {
                "Primitive single-line text input component that accepts standard HTML attributes"
            }
            "input-group" => {
                "Group related input controls with prefix and suffix elements for enhanced form fields"
            }
            "input-otp" => {
                "A one-time password input component for verification codes and secure authentication"
            }
            "kbd" => "Display keyboard shortcuts and key combinations",
            "label" => "Renders an accessible label associated with form controls",
            "link" => "A styled anchor component for navigation with built-in icon support",
            "list-box" => {
                "A listbox displays a list of options and allows a user to select one or more of them"
            }
            "meter" => "A meter represents a quantity within a known range, or a fractional value.",
            "modal" => "Dialog overlay for focused user interactions and important content",
            "number-field" => {
                "Number input fields with increment/decrement buttons, validation, and internationalized formatting"
            }
            "overview" => {
                "Dual Rust + TSX 1:1 port of HeroUI v3 (@heroui/styles 3.2.9) for Native Shell."
            }
            "pagination" => {
                "Page navigation with composable page links, previous/next buttons, and ellipsis indicators"
            }
            "popover" => {
                "Displays rich content in a portal triggered by a button or any custom element"
            }
            "progress-bar" => {
                "A progress bar shows either determinate or indeterminate progress of an operation over time."
            }
            "progress-circle" => {
                "A circular progress indicator that shows determinate or indeterminate progress."
            }
            "radio-group" => "Radio group for selecting a single option from a list",
            "range-calendar" => {
                "Composable date range picker with month grid, navigation, and year picker support built on React Aria RangeCalendar"
            }
            "scroll-shadow" => {
                "Apply visual shadows to indicate scrollable content overflow with automatic detection of scroll position."
            }
            "search-field" => "Search input field with clear button and search icon",
            "select" => {
                "A select displays a collapsible list of options and allows a user to select one of them"
            }
            "separator" => "Visually divide content sections",
            "sheet" => {
                "Swipeable overlay with native scroll snapping, partial positions, and nested sheets"
            }
            "skeleton" => {
                "Skeleton is a placeholder to show a loading state and the expected shape of a component."
            }
            "slider" => "A slider allows a user to select one or more values within a range",
            "spinner" => "A loading indicator component to show pending states",
            "surface" => {
                "Container component that provides surface-level styling and context for child components"
            }
            "switch" => "A toggle switch component for boolean states",
            "table" => {
                "Tables display structured data in rows and columns with support for sorting, selection, column resizing, and infinite scrolling."
            }
            "tabs" => {
                "Tabs organize content into multiple sections and allow users to navigate between them."
            }
            "tag-group" => {
                "A focusable list of tags with support for keyboard navigation, selection, and removal"
            }
            "textarea" => {
                "Primitive multiline text input component that accepts standard HTML attributes"
            }
            "textfield" => {
                "Composition-friendly text fields with labels, descriptions, and inline validation"
            }
            "themes" => {
                "Official HeroUI v3.2.9 light and dark semantic tokens with live accent overrides."
            }
            "time-field" => {
                "Time input field with labels, descriptions, and validation built on React Aria TimeField"
            }
            "toast" => {
                "Display temporary notifications and messages to users with automatic dismissal and customizable placement"
            }
            "toggle-button" => {
                "An interactive toggle control for on/off or selected/unselected states"
            }
            "toggle-button-group" => {
                "Groups multiple ToggleButtons into a unified control, allowing users to select one or multiple options."
            }
            "toolbar" => "A container for interactive controls with arrow key navigation.",
            "tooltip" => "Displays informative text when users hover over or focus on an element",
            "typography" => {
                "A semantic typography primitive for headings, body copy, and inline code built on React Aria Components Text."
            }
            _ => fallback,
        },
        Locale::ZhCn => match slug {
            "handbook-colors" => "HeroUI v3 的调色板与主题系统",
            "handbook-theming" => "使用设计令牌和主题覆写自定义 HeroUI 的设计系统",
            "handbook-dark-mode" => "在 HeroUI v3 中添加浅色、深色以及跟随系统的主题切换",
            "handbook-styling" => "使用样式工具、交互状态与 SlotStyle 覆写自定义 HeroUI 组件",
            "handbook-animation" => "为 HeroUI v3 组件添加流畅的动画和过渡",
            "handbook-composition" => "使用组件组合模式与上下文共享构建灵活的 UI",
            "accordion" => "用于在紧凑空间中组织信息的可折叠内容面板",
            "alert" => "向用户展示重要消息与通知，并提供状态指示",
            "alert-dialog" => "用于关键确认操作的模态对话框，需要用户关注并明确操作",
            "autocomplete" => "结合选择与过滤，让用户从选项列表中搜索并选择",
            "avatar" => "显示用户头像，支持自定义 fallback 内容",
            "avatar-group" => "以叠放或网格展示多个头像，并支持溢出计数",
            "badge" => "相对其他元素定位的小型指示器，常用于通知数量、状态点与标签",
            "breadcrumbs" => "导航面包屑，显示当前页面在层级结构中的位置",
            "button" => "可点击的按钮组件，支持多种变体与状态",
            "button-group" => "将相关按钮组合在一起，保持一致的样式与间距",
            "calendar" => "基于 React Aria Calendar 的可组合日期选择器，支持月网格、导航与年份选择",
            "card" => "灵活容器组件，用于分组相关内容与操作",
            "checkbox" => "复选框允许用户从列表中选择多项，或标记单个项目为选中状态",
            "checkbox-group" => "用于管理多个复选框选择的复选框组组件",
            "chip" => "用于显示标签、状态与分类的小型信息徽章",
            "close-button" => "用于关闭对话框、模态框或 dismiss 内容的按钮组件",
            "color-area" => "二维颜色选择器，允许用户从渐变区域中选择颜色",
            "color-field" => "基于 React Aria ColorField 的颜色输入字段，支持标签、描述与验证",
            "color-picker" => "可组合的颜色选择器，在多个颜色组件间同步颜色值",
            "color-slider" => "颜色滑块允许用户调整颜色值的单个通道",
            "color-swatch" => "颜色值的视觉预览，并提供无障碍支持",
            "color-swatch-picker" => "允许用户从预置调色板中选择颜色的 swatch 列表",
            "combo-box" => "将文本输入与 ListBox 结合，用户可通过输入查询把选项列表过滤为匹配项",
            "date-field" => "基于 React Aria DateField 的日期输入字段，包含标签、说明与校验",
            "date-picker" => {
                "基于 React Aria DatePicker，通过 DateField 与 Calendar 组合的可组合日期选择器"
            }
            "date-range-picker" => {
                "基于 React Aria DateRangePicker，通过 DateField 与 RangeCalendar 组合的可组合日期范围选择器"
            }
            "description" => "为表单字段及其他组件提供补充说明文本",
            "disclosure" => "可折叠区块，包含标题、触发按钮与内容面板",
            "disclosure-group" => "管理多个 Disclosure 项展开状态的容器",
            "drawer" => "用于补充内容与操作的滑出面板",
            "dropdown" => "展示用户可选择的操作或选项列表",
            "error-message" => "用于展示错误的底层错误消息组件",
            "field-error" => "展示表单字段校验错误消息",
            "fieldset" => "将相关表单控件与图例、描述和操作组合在一起",
            "form" => "用于表单校验与提交处理的包裹组件",
            "header" => "来自 @heroui/styles header.css 的分区标题组件。",
            "input" => "接受标准 HTML 属性的原生单行文本输入组件",
            "input-group" => "将相关输入控件与前后缀元素组合，以增强表单字段",
            "input-otp" => "用于验证码与安全认证的一次性密码输入组件",
            "kbd" => "展示键盘快捷键与按键组合",
            "label" => "渲染与表单控件关联的无障碍标签。",
            "link" => "用于导航的样式化锚点组件，内置图标支持。",
            "list-box" => "列表框展示一组选项，并允许用户选择一个或多个。",
            "meter" => "Meter 表示已知范围内的数量，或一个比例值。",
            "modal" => "用于聚焦用户交互与重要内容的对话框遮罩层。",
            "number-field" => "数字输入字段，包含增减按钮、校验与国际化格式化能力。",
            "overview" => {
                "面向 Native Shell 的 HeroUI v3（@heroui/styles 3.2.9）Rust + TSX 双端 1:1 复刻。"
            }
            "pagination" => "分页导航：可组合的页码链接、上一页/下一页按钮与省略号指示器。",
            "popover" => "在由按钮或任意自定义元素触发后，于 portal 中展示丰富内容。",
            "progress-bar" => "进度条用于展示某项操作随时间变化的确定或不确定进度。",
            "progress-circle" => "环形进度指示器，用于展示确定或不确定的进度。",
            "radio-group" => "用于从列表中选择单个选项的单选组。",
            "range-calendar" => {
                "基于 React Aria RangeCalendar 的可组合日期范围选择器，包含月份网格、导航与年份选择支持。"
            }
            "scroll-shadow" => "通过阴影提示可滚动溢出内容，并根据滚动位置自动检测显示或隐藏。",
            "search-field" => "搜索输入字段，包含清除按钮与搜索图标。",
            "select" => "Select 展示可折叠的选项列表，并允许用户从中选择一项。",
            "separator" => "在内容区块之间进行视觉分隔。",
            "sheet" => "支持原生滚动吸附、分段展开和嵌套的滑动面板",
            "skeleton" => "Skeleton 用于展示加载状态，并预览组件的预期形状。",
            "slider" => "Slider 允许用户在范围内选择一个或多个值。",
            "spinner" => "用于展示等待或处理中状态的加载指示组件。",
            "surface" => "提供表面级样式与子组件上下文的容器组件。",
            "switch" => "用于布尔状态的开关组件。",
            "table" => "表格以行和列展示结构化数据，支持排序、选择、列宽调整与无限滚动。",
            "tabs" => "Tabs 将内容组织为多个区块，并允许用户在它们之间导航。",
            "tag-group" => "可聚焦的标签列表，支持键盘导航、选择与移除。",
            "textarea" => "原语级多行文本输入组件，可接受标准 HTML 属性。",
            "textfield" => "便于组合的文本字段，包含标签、说明与内联校验。",
            "themes" => "官方 HeroUI v3.2.9 浅色/深色语义令牌与实时强调色切换。",
            "time-field" => "基于 React Aria TimeField 的时间输入字段，包含标签、说明与校验。",
            "toast" => "向用户展示临时通知与消息，支持自动消失与可定制的放置位置。",
            "toggle-button" => "用于在开启/关闭或已选中/未选中状态之间切换的交互式切换控件。",
            "toggle-button-group" => {
                "将多个 ToggleButton 组合为统一控件，允许用户选择单个或多个选项。"
            }
            "toolbar" => "用于承载可交互控件的容器，并支持方向键导航。",
            "tooltip" => "当用户悬停或聚焦某个元素时，展示提示性文本。",
            "typography" => {
                "面向标题、正文与行内代码的语义化排版原语，基于 React Aria Components 的 Text 构建。"
            }
            _ => fallback,
        },
    }
}
