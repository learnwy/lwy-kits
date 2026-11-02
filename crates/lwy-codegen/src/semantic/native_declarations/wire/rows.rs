//! Closed resource rows on the original decoder.
use super::super::admission;
use super::*;
impl<'a, 'w, 'r, 'c> Reader<'a, 'w, 'r, 'c> {
    fn function(&mut self) -> Result<CNativeFunctionV1, E> {
        self.token(b'{')?;
        self.field("header", true)?;
        let header = self.header()?;
        self.field("id", false)?;
        let id = self.enum_id(FunctionId::ALL, FunctionId::spelling)?;
        self.field("prototype", false)?;
        let prototype = self.prototype()?;
        self.token(b'}')?;
        if header != id.header() {
            return Err(E::HeaderMismatch);
        }
        self.check_proto(&prototype, id.prototype())?;
        Ok(CNativeFunctionV1 {
            id,
            header,
            prototype,
        })
    }
    fn callback(&mut self) -> Result<CNativeCallbackV1, E> {
        self.token(b'{')?;
        self.field("header", true)?;
        let header = self.header()?;
        self.field("id", false)?;
        let id = self.enum_id(CallbackId::ALL, CallbackId::spelling)?;
        self.field("prototype", false)?;
        let prototype = self.prototype()?;
        self.token(b'}')?;
        if header != id.header() {
            return Err(E::HeaderMismatch);
        }
        self.check_proto(&prototype, id.prototype())?;
        Ok(CNativeCallbackV1 {
            id,
            header,
            prototype,
        })
    }
    fn type_row(&mut self) -> Result<CNativeTypeV1, E> {
        self.token(b'{')?;
        self.field("form", true)?;
        let form = match self.text()? {
            "record" => CNativeTypeFormV1::Record,
            "enum" => CNativeTypeFormV1::Enum,
            "alias" => CNativeTypeFormV1::Alias,
            "opaque" => CNativeTypeFormV1::Opaque,
            _ => return Err(E::UnknownType),
        };
        self.field("header", false)?;
        let header = self.header()?;
        self.field("id", false)?;
        let id = self.enum_id(NativeTypeId::ALL, NativeTypeId::spelling)?;
        self.token(b'}')?;
        if (header, form) != id.definition() {
            return Err(E::NativePrototypeMismatch);
        }
        Ok(CNativeTypeV1 { id, header, form })
    }
    fn digest(&mut self) -> Result<Digest, E> {
        let text = self.text()?;
        admission::validate_digest(text, self.work)?;
        self.work.admit_items(64).map_err(admission::mapped)?;
        Ok(Digest(text.to_owned()))
    }
    pub(super) fn resource(&mut self) -> Result<Resource, E> {
        self.token(b'{')?;
        self.field("abi", true)?;
        self.token(b'{')?;
        for (i, (key, value)) in [
            ("composition", 1),
            ("linked", 1),
            ("record", 3),
            ("runtime", 2),
            ("source_call", 4),
            ("source_config", 5),
            ("source_image", 1),
            ("value", 1),
            ("value_composition", 1),
        ]
        .iter()
        .enumerate()
        {
            self.field(key, i == 0)?;
            if self.number()? != *value {
                return Err(E::UnknownCatalogue);
            }
        }
        self.token(b'}')?;
        self.field("callbacks", false)?;
        let callbacks = self.array(16, Self::callback)?;
        self.field("catalogue_revision", false)?;
        if self.number()? != 1 {
            return Err(E::UnknownCatalogue);
        }
        self.field("functions", false)?;
        let functions = self.array(96, Self::function)?;
        self.field("headers", false)?;
        let headers = self.array(32, |r| {
            r.token(b'{')?;
            r.field("id", true)?;
            let id = r.header()?;
            r.field("sha256", false)?;
            let digest = r.digest()?;
            r.token(b'}')?;
            Ok((id, digest))
        })?;
        self.field("package", false)?;
        self.token(b'{')?;
        self.field("name", true)?;
        if self.text()? != "LwyApp" {
            return Err(E::PackageMismatch);
        }
        self.field("version", false)?;
        let text = self.text()?;
        admission::version(text, self.work)?;
        let version = text.to_owned();
        self.token(b'}')?;
        self.field("schema", false)?;
        if self.text()? != "lwy.app.source-call-contract.v1" {
            return Err(E::UnknownSchema);
        }
        self.field("selectors", false)?;
        let selectors = self.array(7, |r| {
            r.token(b'{')?;
            r.field("id", true)?;
            let id = r.enum_id(CSourceHelperApi::ALL, CSourceHelperApi::spelling)?;
            r.field("revision", false)?;
            let n = r.number()?;
            r.token(b'}')?;
            Ok((id, n))
        })?;
        if selectors
            != [
                (CSourceHelperApi::SourceCallV4, 4),
                (CSourceHelperApi::SourceCompositionV1, 1),
                (CSourceHelperApi::ValueCompositionV1, 1),
            ]
        {
            return Err(E::UnsupportedSelection);
        }
        self.field("support", false)?;
        let support = self.array(7, |r| {
            r.token(b'{')?;
            r.field("id", true)?;
            let id = r.enum_id(CSourceSupportApiV1::ALL, CSourceSupportApiV1::spelling)?;
            r.field("revision", false)?;
            let n = r.number()?;
            r.token(b'}')?;
            Ok((id, n))
        })?;
        if support.len() != CSourceSupportApiV1::ALL.len() {
            return Err(E::MissingDeclaration);
        }
        for ((id, n), want) in support.iter().zip(CSourceSupportApiV1::ALL) {
            if id != want
                || *n
                    != if *id == CSourceSupportApiV1::RuntimeV2 {
                        2
                    } else {
                        1
                    }
            {
                return Err(E::UnsupportedSelection);
            }
        }
        self.field("surface", false)?;
        if self.text()? != "c01-v1" {
            return Err(E::UnknownCatalogue);
        }
        self.field("types", false)?;
        let types = self.array(128, Self::type_row)?;
        self.token(b'}')?;
        self.token(b'\n')?;
        if self.cursor != self.bytes.len() {
            return Err(E::NonCanonical);
        }
        admission::set(
            &functions,
            FunctionId::ALL,
            |v| v.id,
            FunctionId::spelling,
            self.work,
        )?;
        admission::set(
            &callbacks,
            CallbackId::ALL,
            |v| v.id,
            CallbackId::spelling,
            self.work,
        )?;
        admission::set(
            &types,
            NativeTypeId::ALL,
            |v| v.id,
            NativeTypeId::spelling,
            self.work,
        )?;
        admission::set(
            &headers,
            HeaderId::ALL,
            |v| v.0,
            HeaderId::spelling,
            self.work,
        )?;
        Ok(Resource {
            functions,
            callbacks,
            types,
            headers,
            version,
        })
    }
}
