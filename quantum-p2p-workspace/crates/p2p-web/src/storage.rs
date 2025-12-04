//! OPFS (Origin Private File System) storage implementation
//! 
//! Provides persistent file storage in browsers using the File System Access API.
//! This allows seamless file access without download/upload dialogs.

use crate::{console_log, error::*, Result};
use js_sys::{ArrayBuffer, Object, Promise, Reflect, Uint8Array};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::FileSystemDirectoryHandle;

/// File metadata stored in IndexedDB
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FileMetadata {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub hash: String,
    pub mime_type: Option<String>,
    pub created_at: u64,
    pub modified_at: u64,
    pub synced: bool,
}

/// Simple in-memory metadata database (IndexedDB would be better for production)
pub struct MetadataDb {
    files: HashMap<String, FileMetadata>,
}

impl MetadataDb {
    pub fn new() -> Self {
        MetadataDb {
            files: HashMap::new(),
        }
    }

    pub fn insert(&mut self, metadata: FileMetadata) {
        self.files.insert(metadata.path.clone(), metadata);
    }

    pub fn get(&self, path: &str) -> Option<&FileMetadata> {
        self.files.get(path)
    }

    pub fn remove(&mut self, path: &str) -> Option<FileMetadata> {
        self.files.remove(path)
    }

    pub async fn get_all(&self, _store: &str) -> Result<Vec<FileMetadata>> {
        Ok(self.files.values().cloned().collect())
    }
}

/// OPFS-based storage for P2P files
#[wasm_bindgen]
pub struct OpfsStorage {
    root: FileSystemDirectoryHandle,
    metadata_db: MetadataDb,
}

impl OpfsStorage {
    /// Create a new OPFS storage instance (async constructor)
    pub async fn new() -> Result<OpfsStorage> {
        Self::create().await
    }

    /// Create a new OPFS storage instance
    pub async fn create() -> Result<OpfsStorage> {
        let window = web_sys::window().ok_or(WebP2PError::NotSupported("No window".into()))?;
        let navigator = window.navigator();
        
        // Get OPFS root directory
        let storage = navigator.storage();
        let root_promise: Promise = Reflect::get(&storage, &"getDirectory".into())
            .map_err(|_| WebP2PError::NotSupported("OPFS not supported".into()))?
            .dyn_into::<js_sys::Function>()
            .map_err(|_| WebP2PError::NotSupported("OPFS not supported".into()))?
            .call0(&storage)
            .map_err(|_| WebP2PError::NotSupported("OPFS not supported".into()))?
            .dyn_into()
            .map_err(|_| WebP2PError::NotSupported("OPFS not supported".into()))?;
        
        let root: FileSystemDirectoryHandle = JsFuture::from(root_promise)
            .await?
            .dyn_into()
            .map_err(|_| WebP2PError::Storage("Failed to get OPFS root".into()))?;

        console_log!("[OPFS] Storage initialized");

        Ok(OpfsStorage { 
            root,
            metadata_db: MetadataDb::new(),
        })
    }

    /// Write a file to OPFS
    pub async fn write_file(&mut self, path: &str, data: &[u8]) -> Result<FileMetadata> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        
        // Navigate/create directories
        let mut current_dir = self.root.clone();
        for i in 0..parts.len().saturating_sub(1) {
            current_dir = self.get_or_create_directory(&current_dir, parts[i]).await?;
        }

        // Get or create file
        let filename = parts.last().ok_or(WebP2PError::Storage("Invalid path".into()))?;
        let file_handle = self.get_or_create_file(&current_dir, filename).await?;

        // Write data using createWritable
        let writable_promise: Promise = Reflect::get(&file_handle, &"createWritable".into())?
            .dyn_into::<js_sys::Function>()?
            .call0(&file_handle)?
            .dyn_into()?;
        
        let writable = JsFuture::from(writable_promise).await?;
        
        // Write the data
        let array = Uint8Array::from(data);
        let write_promise: Promise = Reflect::get(&writable, &"write".into())?
            .dyn_into::<js_sys::Function>()?
            .call1(&writable, &array)?
            .dyn_into()?;
        JsFuture::from(write_promise).await?;
        
        // Close the stream
        let close_promise: Promise = Reflect::get(&writable, &"close".into())?
            .dyn_into::<js_sys::Function>()?
            .call0(&writable)?
            .dyn_into()?;
        JsFuture::from(close_promise).await?;

        // Calculate hash
        let hash = self.hash_data(data);

        // Create metadata
        let now = js_sys::Date::now() as u64;
        let metadata = FileMetadata {
            name: filename.to_string(),
            path: path.to_string(),
            size: data.len() as u64,
            hash,
            mime_type: self.guess_mime_type(filename),
            created_at: now,
            modified_at: now,
            synced: false,
        };

        // Store in metadata db
        self.metadata_db.insert(metadata.clone());

        console_log!("[OPFS] Wrote file: {} ({} bytes)", path, data.len());

        Ok(metadata)
    }

    /// Read a file from OPFS
    pub async fn read_file(&self, path: &str) -> Result<Vec<u8>> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        
        // Navigate directories
        let mut current_dir = self.root.clone();
        for i in 0..parts.len().saturating_sub(1) {
            current_dir = self.get_directory(&current_dir, parts[i]).await?;
        }

        // Get file
        let filename = parts.last().ok_or(WebP2PError::FileNotFound(path.into()))?;
        let file_handle = self.get_file(&current_dir, filename).await?;

        // Get file blob
        let file_promise: Promise = Reflect::get(&file_handle, &"getFile".into())?
            .dyn_into::<js_sys::Function>()?
            .call0(&file_handle)?
            .dyn_into()?;
        let file = JsFuture::from(file_promise).await?;

        // Read as array buffer
        let buffer_promise: Promise = Reflect::get(&file, &"arrayBuffer".into())?
            .dyn_into::<js_sys::Function>()?
            .call0(&file)?
            .dyn_into()?;
        let buffer: ArrayBuffer = JsFuture::from(buffer_promise).await?.dyn_into()
            .map_err(|_| WebP2PError::Storage("Failed to read file".into()))?;

        let array = Uint8Array::new(&buffer);
        let data = array.to_vec();

        console_log!("[OPFS] Read file: {} ({} bytes)", path, data.len());

        Ok(data)
    }

    /// Check if OPFS is supported
    pub fn is_supported() -> bool {
        if let Some(window) = web_sys::window() {
            let navigator = window.navigator();
            let storage = navigator.storage();
            Reflect::has(&storage, &"getDirectory".into()).unwrap_or(false)
        } else {
            false
        }
    }

    async fn get_or_create_directory(
        &self,
        parent: &FileSystemDirectoryHandle,
        name: &str,
    ) -> Result<FileSystemDirectoryHandle> {
        let options = Object::new();
        Reflect::set(&options, &"create".into(), &true.into())?;

        let promise: Promise = Reflect::get(parent, &"getDirectoryHandle".into())?
            .dyn_into::<js_sys::Function>()?
            .call2(parent, &name.into(), &options)?
            .dyn_into()?;

        JsFuture::from(promise)
            .await?
            .dyn_into()
            .map_err(|_| WebP2PError::Storage("Failed to create directory".into()))
    }

    async fn get_directory(
        &self,
        parent: &FileSystemDirectoryHandle,
        name: &str,
    ) -> Result<FileSystemDirectoryHandle> {
        let promise: Promise = Reflect::get(parent, &"getDirectoryHandle".into())?
            .dyn_into::<js_sys::Function>()?
            .call1(parent, &name.into())?
            .dyn_into()?;

        JsFuture::from(promise)
            .await?
            .dyn_into()
            .map_err(|_| WebP2PError::FileNotFound(name.into()))
    }

    async fn get_or_create_file(
        &self,
        parent: &FileSystemDirectoryHandle,
        name: &str,
    ) -> Result<JsValue> {
        let options = Object::new();
        Reflect::set(&options, &"create".into(), &true.into())?;

        let promise: Promise = Reflect::get(parent, &"getFileHandle".into())?
            .dyn_into::<js_sys::Function>()?
            .call2(parent, &name.into(), &options)?
            .dyn_into()?;

        JsFuture::from(promise)
            .await
            .map_err(|e| WebP2PError::Storage(format!("Failed to create file: {:?}", e)))
    }

    async fn get_file(
        &self,
        parent: &FileSystemDirectoryHandle,
        name: &str,
    ) -> Result<JsValue> {
        let promise: Promise = Reflect::get(parent, &"getFileHandle".into())?
            .dyn_into::<js_sys::Function>()?
            .call1(parent, &name.into())?
            .dyn_into()?;

        JsFuture::from(promise)
            .await
            .map_err(|_| WebP2PError::FileNotFound(name.into()))
    }

    fn hash_data(&self, data: &[u8]) -> String {
        let hash = blake3::hash(data);
        hash.to_hex().to_string()
    }

    fn guess_mime_type(&self, filename: &str) -> Option<String> {
        let ext = filename.rsplit('.').next()?;
        match ext.to_lowercase().as_str() {
            "txt" => Some("text/plain".into()),
            "html" | "htm" => Some("text/html".into()),
            "css" => Some("text/css".into()),
            "js" => Some("application/javascript".into()),
            "json" => Some("application/json".into()),
            "png" => Some("image/png".into()),
            "jpg" | "jpeg" => Some("image/jpeg".into()),
            "gif" => Some("image/gif".into()),
            "svg" => Some("image/svg+xml".into()),
            "pdf" => Some("application/pdf".into()),
            _ => None,
        }
    }

    /// Delete a file from OPFS
    pub async fn delete_file(&mut self, path: &str) -> Result<()> {
        let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
        
        // Navigate directories
        let mut current_dir = self.root.clone();
        for i in 0..parts.len().saturating_sub(1) {
            current_dir = self.get_directory(&current_dir, parts[i]).await?;
        }

        // Delete file
        let filename = parts.last().ok_or(WebP2PError::FileNotFound(path.into()))?;
        
        let options = Object::new();
        Reflect::set(&options, &"recursive".into(), &false.into())?;

        let promise: Promise = Reflect::get(&current_dir, &"removeEntry".into())?
            .dyn_into::<js_sys::Function>()?
            .call2(&current_dir, &(*filename).into(), &options)?
            .dyn_into()?;

        JsFuture::from(promise).await?;

        // Remove from metadata
        self.metadata_db.remove(path);

        console_log!("[OPFS] Deleted file: {}", path);

        Ok(())
    }

    /// Get file metadata
    pub async fn get_metadata(&self, path: &str) -> Result<JsValue> {
        let metadata = self.metadata_db.get(path)
            .ok_or(WebP2PError::FileNotFound(path.into()))?;
        Ok(serde_wasm_bindgen::to_value(metadata)?)
    }

    /// Get all file metadata
    pub async fn get_all_metadata(&self) -> Result<JsValue> {
        let all = self.metadata_db.get_all("files").await?;
        Ok(serde_wasm_bindgen::to_value(&all)?)
    }
}
