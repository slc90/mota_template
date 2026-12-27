//! 数据库组件与查看器共用的详情声明和读取接口。

mod registry;

#[doc(hidden)]
pub use inventory;
pub use mota_details_derive::ViewerDetails;
#[doc(hidden)]
pub use registry::Registration;
pub use registry::{DetailRegistry, Details, ViewerDetails};
