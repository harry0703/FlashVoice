#[macro_export]
macro_rules! common_derives {
    ($item:item) => {
        #[derive(
            PartialEq,
            Debug,
            Clone,
            serde::Serialize,
            serde::Deserialize,
            specta::Type,
            schemars::JsonSchema,
        )]
        #[schemars(deny_unknown_fields)]
        $item
    };
}

common_derives! {
    pub struct RecordingSegment {
        pub index: u32,
        pub text: String,
        pub start_ms: Option<u64>,
        pub end_ms: Option<u64>,
    }
}

common_derives! {
    pub struct ListenOutputChunk {
        pub words: Vec<RecordingSegment>,
    }
}
