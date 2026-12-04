//! Utilidades de maquetación sobre `printpdf` (coordenadas en mm, origen arriba).

use printpdf::*;

pub const MM_A_PT: f32 = 2.834_646;

#[derive(Clone)]
pub struct Fuentes {
    pub normal: PdfFontHandle,
    pub bold: PdfFontHandle,
}

/// Registra fuentes con soporte Unicode (preferentemente del sistema) para que
/// los acentos se rendericen bien. Si no encuentra ninguna, usa Helvetica.
pub fn preparar_fuentes(doc: &mut PdfDocument) -> Fuentes {
    let normal =
        cargar_fuente(doc, false).unwrap_or(PdfFontHandle::Builtin(BuiltinFont::Helvetica));
    let bold =
        cargar_fuente(doc, true).unwrap_or(PdfFontHandle::Builtin(BuiltinFont::HelveticaBold));
    Fuentes { normal, bold }
}

fn cargar_fuente(doc: &mut PdfDocument, bold: bool) -> Option<PdfFontHandle> {
    let candidatos: &[&str] = if bold {
        &[
            "C:/Windows/Fonts/segoeuib.ttf",
            "C:/Windows/Fonts/arialbd.ttf",
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ]
    } else {
        &[
            "C:/Windows/Fonts/segoeui.ttf",
            "C:/Windows/Fonts/arial.ttf",
            "/System/Library/Fonts/Supplemental/Arial.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        ]
    };

    for ruta in candidatos {
        let Ok(bytes) = std::fs::read(ruta) else {
            continue;
        };
        let mut warnings = Vec::new();
        if let Some(font) = ParsedFont::from_bytes(&bytes, 0, &mut warnings) {
            let id = doc.add_font(&font);
            return Some(PdfFontHandle::External(id));
        }
    }

    None
}

fn color(rgb: [f32; 3]) -> Color {
    Color::Rgb(Rgb {
        r: rgb[0],
        g: rgb[1],
        b: rgb[2],
        icc_profile: None,
    })
}

pub const NEGRO: [f32; 3] = [0.10, 0.10, 0.10];
pub const GRIS: [f32; 3] = [0.45, 0.45, 0.45];
pub const ROJO: [f32; 3] = [0.75, 0.12, 0.12];

/// Constructor de una página con cursor vertical medido desde el borde superior.
pub struct PageBuilder {
    pub ops: Vec<Op>,
    pub width: f32,
    pub height: f32,
    pub margin: f32,
    pub y: f32,
    fuentes: Fuentes,
}

impl PageBuilder {
    pub fn new(width: f32, height: f32, margin: f32, fuentes: Fuentes) -> Self {
        Self {
            ops: Vec::new(),
            width,
            height,
            margin,
            y: margin,
            fuentes,
        }
    }

    fn y_pdf(&self, y_top: f32) -> f32 {
        self.height - y_top
    }

    pub fn texto(&mut self, x: f32, texto: &str, size: f32, bold: bool) {
        self.texto_color(x, self.y, texto, size, bold, NEGRO);
    }

    pub fn texto_color(
        &mut self,
        x: f32,
        y_top: f32,
        texto: &str,
        size: f32,
        bold: bool,
        rgb: [f32; 3],
    ) {
        let font = if bold {
            self.fuentes.bold.clone()
        } else {
            self.fuentes.normal.clone()
        };
        let y = self.y_pdf(y_top);

        self.ops.push(Op::SaveGraphicsState);
        self.ops.push(Op::StartTextSection);
        self.ops.push(Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(y)),
        });
        self.ops.push(Op::SetFont {
            font,
            size: Pt(size),
        });
        self.ops.push(Op::SetFillColor { col: color(rgb) });
        self.ops.push(Op::ShowText {
            items: vec![TextItem::Text(texto.to_string())],
        });
        self.ops.push(Op::EndTextSection);
        self.ops.push(Op::RestoreGraphicsState);
    }

    pub fn texto_derecha(&mut self, x_derecha: f32, texto: &str, size: f32, bold: bool) {
        let ancho = ancho_mm(texto, size);
        self.texto(x_derecha - ancho, texto, size, bold);
    }

    pub fn texto_centro(&mut self, texto: &str, size: f32, bold: bool) {
        let ancho = ancho_mm(texto, size);
        self.texto((self.width - ancho) / 2.0, texto, size, bold);
    }

    pub fn texto_wrap(
        &mut self,
        x: f32,
        ancho_mm: f32,
        texto: &str,
        size: f32,
        bold: bool,
        interlineado: f32,
    ) {
        let max = caracteres_por_linea(ancho_mm, size);
        for linea in envolver(texto, max) {
            self.texto(x, &linea, size, bold);
            self.y += interlineado;
        }
    }

    pub fn linea(&mut self, x1: f32, x2: f32, grosor: f32) {
        let y = self.y_pdf(self.y);
        self.ops.push(Op::SetOutlineColor { col: color(GRIS) });
        self.ops.push(Op::SetOutlineThickness { pt: Pt(grosor) });
        self.ops.push(Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(x1), Mm(y)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(x2), Mm(y)),
                        bezier: false,
                    },
                ],
                is_closed: false,
            },
        });
    }

    pub fn avanzar(&mut self, mm: f32) {
        self.y += mm;
    }

    pub fn espacio_restante(&self) -> f32 {
        self.height - self.margin - self.y
    }

    pub fn finalizar(self) -> PdfPage {
        PdfPage::new(Mm(self.width), Mm(self.height), self.ops)
    }
}

/// Documento multipágina con paginación automática para reportes.
pub struct ReportBuilder {
    doc: PdfDocument,
    width: f32,
    height: f32,
    margin: f32,
    fuentes: Fuentes,
    pages: Vec<PdfPage>,
    page: PageBuilder,
}

impl ReportBuilder {
    pub fn new(titulo: &str, width: f32, height: f32, margin: f32) -> Self {
        let mut doc = PdfDocument::new(titulo);
        let fuentes = preparar_fuentes(&mut doc);
        let page = PageBuilder::new(width, height, margin, fuentes.clone());

        Self {
            doc,
            width,
            height,
            margin,
            fuentes,
            pages: Vec::new(),
            page,
        }
    }

    pub fn page(&mut self) -> &mut PageBuilder {
        &mut self.page
    }

    pub fn nueva_pagina(&mut self) {
        let page = std::mem::replace(
            &mut self.page,
            PageBuilder::new(self.width, self.height, self.margin, self.fuentes.clone()),
        );
        self.pages.push(page.finalizar());
    }

    pub fn asegurar(&mut self, mm: f32) {
        if self.page.y + mm > self.height - self.margin {
            self.nueva_pagina();
        }
    }

    pub fn finalizar(mut self) -> Vec<u8> {
        self.pages.push(self.page.finalizar());
        let mut warnings = Vec::new();
        self.doc
            .with_pages(self.pages)
            .save(&PdfSaveOptions::default(), &mut warnings)
    }
}

pub fn ancho_mm(texto: &str, size_pt: f32) -> f32 {
    texto.chars().count() as f32 * size_pt * 0.5 / MM_A_PT
}

pub fn caracteres_por_linea(ancho_mm: f32, size_pt: f32) -> usize {
    let ancho_caracter = size_pt * 0.5 / MM_A_PT;
    ((ancho_mm / ancho_caracter).floor() as usize).max(1)
}

pub fn envolver(texto: &str, max_caracteres: usize) -> Vec<String> {
    let mut lineas = Vec::new();
    let mut actual = String::new();

    for palabra in texto.split_whitespace() {
        let largo_palabra = palabra.chars().count();
        let nuevo_largo = if actual.is_empty() {
            largo_palabra
        } else {
            actual.chars().count() + 1 + largo_palabra
        };

        if nuevo_largo > max_caracteres && !actual.is_empty() {
            lineas.push(std::mem::take(&mut actual));
            actual.push_str(palabra);
        } else {
            if !actual.is_empty() {
                actual.push(' ');
            }
            actual.push_str(palabra);
        }
    }

    if !actual.is_empty() {
        lineas.push(actual);
    }
    if lineas.is_empty() {
        lineas.push(String::new());
    }

    lineas
}

pub fn truncar(texto: &str, max_caracteres: usize) -> String {
    if texto.chars().count() <= max_caracteres {
        return texto.to_string();
    }
    let mut recortado: String = texto
        .chars()
        .take(max_caracteres.saturating_sub(1))
        .collect();
    recortado.push('…');
    recortado
}

pub fn moneda(valor: f64, simbolo: &str) -> String {
    if valor < 0.0 {
        format!("-{}{:.2}", simbolo, valor.abs())
    } else {
        format!("{}{:.2}", simbolo, valor)
    }
}

#[derive(Clone, Copy)]
pub enum Alineacion {
    Izquierda,
    Derecha,
}

/// Dibuja una fila de columnas en posiciones fijas (x en mm).
pub fn fila_reporte(
    builder: &mut ReportBuilder,
    celdas: &[(f32, String, Alineacion)],
    size: f32,
    bold: bool,
    alto: f32,
) {
    builder.asegurar(alto);
    let page = builder.page();
    for (x, texto, alineacion) in celdas {
        match alineacion {
            Alineacion::Izquierda => page.texto(*x, texto, size, bold),
            Alineacion::Derecha => page.texto_derecha(*x, texto, size, bold),
        }
    }
    page.avanzar(alto);
}

/// Encabezado común de reportes (empresa + título + subtítulo).
pub fn encabezado_reporte(
    page: &mut PageBuilder,
    config: &crate::models::ConfigEmpresa,
    titulo: &str,
    subtitulo: &str,
) {
    page.texto(page.margin, &config.nombre, 16.0, true);
    page.avanzar(7.0);

    if !config.direccion.trim().is_empty() {
        page.texto(page.margin, &config.direccion, 8.5, false);
        page.avanzar(4.0);
    }

    let mut contacto = Vec::new();
    if !config.telefono.trim().is_empty() {
        contacto.push(format!("Tel: {}", config.telefono));
    }
    if !config.identificacion.trim().is_empty() {
        contacto.push(format!("ID: {}", config.identificacion));
    }
    if !contacto.is_empty() {
        page.texto(page.margin, &contacto.join("     "), 8.5, false);
        page.avanzar(4.0);
    }

    page.avanzar(3.0);
    page.linea(page.margin, page.width - page.margin, 0.6);
    page.avanzar(6.0);

    page.texto(page.margin, titulo, 13.0, true);
    page.avanzar(6.0);
    if !subtitulo.is_empty() {
        page.texto(page.margin, subtitulo, 9.0, false);
        page.avanzar(5.0);
    }
    page.avanzar(2.0);
}

pub const ANCHO_A4: f32 = 210.0;
pub const ALTO_A4: f32 = 297.0;
pub const MARGEN_A4: f32 = 15.0;
