#![deny(clippy::all)]

#[macro_use]
extern crate napi_derive;

use std::fs::File;
use std::io::{BufReader, Read};

use md5::{Digest, Md5};
use napi::bindgen_prelude::AsyncTask;
use napi::{Env, Task};

/**
 * 计算文件的 MD5 哈希值。
 */
fn calculate_md5(path: &str) -> napi::Result<String> {
  let file =
    File::open(path).map_err(|error| napi::Error::from_reason(format!("文件打开失败: {error}")))?;
  let mut reader = BufReader::with_capacity(65536, file);
  let mut hasher = Md5::new();
  let mut buffer = [0; 65536];

  loop {
    let bytes_read = reader
      .read(&mut buffer)
      .map_err(|error| napi::Error::from_reason(format!("文件读取失败: {error}")))?;

    if bytes_read == 0 {
      break;
    }

    hasher.update(&buffer[..bytes_read]);
  }

  Ok(format!("{:x}", hasher.finalize()))
}

pub struct Md5Task {
  path: String,
}

impl Task for Md5Task {
  type Output = String;
  type JsValue = String;

  fn compute(&mut self) -> napi::Result<Self::Output> {
    calculate_md5(&self.path)
  }

  fn resolve(&mut self, _env: Env, output: Self::Output) -> napi::Result<Self::JsValue> {
    Ok(output)
  }
}

#[napi]
pub fn md5(path: String) -> napi::Result<String> {
  calculate_md5(&path)
}

#[napi(js_name = md5Async, ts_return_type = "Promise<string>")]
pub fn md5_async(path: String) -> AsyncTask<Md5Task> {
  AsyncTask::new(Md5Task { path })
}
