use clap::{Args, Parser, Subcommand};
use textdistance::algorithms::vector::{
    chebyshev::Chebyshev,
    correlation::Correlation,
    euclidean::Euclidean,
    kulsinski::Kulsinski,
    mahalanobis::{matrix_inverse, Mahalanobis},
    manhattan::Manhattan,
    minkowski::Minkowski,
};
use textdistance::{Distance, Similarity, VectorDistance};

#[derive(Args)]
struct VectorArgs {
    /// First vector: comma-separated finite floats
    #[arg(allow_hyphen_values = true)]
    v1: String,
    /// Second vector: comma-separated finite floats
    #[arg(allow_hyphen_values = true)]
    v2: String,
}

fn parse_vector(input: &str) -> Result<Vec<f64>, String> {
    input
        .split(',')
        .enumerate()
        .map(|(i, part)| {
            let value = part
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("component {} must be a number, got {:?}", i + 1, part))?;
            if !value.is_finite() {
                return Err(format!("component {} must be finite", i + 1));
            }
            Ok(value)
        })
        .collect()
}

fn parse_p(input: &str) -> Result<f64, String> {
    let p = input
        .parse::<f64>()
        .map_err(|_| "p must be a number".to_string())?;
    if !p.is_finite() || p < 1.0 {
        return Err("p must be finite and at least 1".into());
    }
    Ok(p)
}

fn parse_weight(input: &str) -> Result<f64, String> {
    let weight = input
        .parse::<f64>()
        .map_err(|_| "weight must be a number".to_string())?;
    if !weight.is_finite() || weight <= 0.0 {
        return Err("weight must be finite and positive".into());
    }
    Ok(weight)
}

fn vector_output(args: VectorArgs, distance: impl FnOnce(&[f64], &[f64]) -> Result<f64, String>) {
    let result = (|| {
        let a = parse_vector(&args.v1).map_err(|error| format!("first vector: {error}"))?;
        let b = parse_vector(&args.v2).map_err(|error| format!("second vector: {error}"))?;
        if a.len() != b.len() {
            return Err(format!(
                "vectors must have the same length (got {} and {})",
                a.len(),
                b.len()
            ));
        }
        let result = distance(&a, &b)?;
        if !result.is_finite() {
            return Err("vector distance is not finite; check the input magnitudes".into());
        }
        Ok(result)
    })();
    match result {
        Ok(value) => println!("{value}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(2);
        }
    }
}

fn print_distance(args: VectorArgs, algorithm: impl VectorDistance) {
    vector_output(args, |a, b| Ok(algorithm.vector_distance(a, b)));
}

/// Parse a square, symmetric positive-definite covariance matrix and reuse
/// the library's matrix inverse helper. Rows are separated by semicolons.
fn inverse_covariance(input: &str, dimension: usize) -> Result<Vec<Vec<f64>>, String> {
    let matrix = input
        .split(';')
        .enumerate()
        .map(|(i, row)| {
            parse_vector(row).map_err(|error| format!("covariance row {}: {error}", i + 1))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if matrix.len() != dimension || matrix.iter().any(|row| row.len() != dimension) {
        return Err(format!("covariance matrix must be {dimension}x{dimension}"));
    }
    for (i, row) in matrix.iter().enumerate() {
        if row
            .iter()
            .enumerate()
            .any(|(j, value)| *value != matrix[j][i])
        {
            return Err("covariance matrix must be symmetric".into());
        }
    }

    // A covariance must be positive definite to define a Mahalanobis metric.
    // Cholesky factorization detects non-positive pivots without changing
    // the existing library distance implementation.
    let mut lower: Vec<Vec<f64>> = Vec::with_capacity(dimension);
    for (i, row) in matrix.iter().enumerate() {
        let mut factor: Vec<f64> = Vec::with_capacity(i + 1);
        for (j, &value) in row.iter().take(i).enumerate() {
            let dot: f64 = factor.iter().zip(&lower[j]).map(|(a, b)| a * b).sum();
            factor.push((value - dot) / lower[j][j]);
        }
        let pivot = row[i] - factor.iter().map(|entry| entry * entry).sum::<f64>();
        if !pivot.is_finite() || pivot <= 0.0 {
            return Err("covariance matrix must be positive definite".into());
        }
        factor.push(pivot.sqrt());
        lower.push(factor);
    }
    let inverse =
        matrix_inverse(&matrix).ok_or("covariance matrix is singular or ill-conditioned")?;
    if inverse.iter().flatten().any(|value| !value.is_finite()) {
        return Err("inverse covariance matrix contains non-finite values".into());
    }
    Ok(inverse)
}

mod edit {
    pub use textdistance::algorithms::edit::*;
}
mod token {
    pub use textdistance::algorithms::token::*;
}
mod seq {
    pub use textdistance::algorithms::sequence::*;
}
mod simple {
    pub use textdistance::algorithms::simple::*;
}
mod phonetic {
    pub use textdistance::algorithms::phonetic::*;
}
mod compression {
    pub use textdistance::algorithms::compression::*;
}

#[derive(Parser)]
#[command(name = "textdistance")]
#[command(about = "Compute distance between sequences")]
#[command(version = "4.6.2")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Hamming {
        s1: String,
        s2: String,
    },
    Levenshtein {
        s1: String,
        s2: String,
    },
    DamerauLevenshtein {
        s1: String,
        s2: String,
    },
    Jaro {
        s1: String,
        s2: String,
    },
    JaroWinkler {
        s1: String,
        s2: String,
    },
    StrCmp95 {
        s1: String,
        s2: String,
    },
    Mlipns {
        s1: String,
        s2: String,
    },
    NeedlemanWunsch {
        s1: String,
        s2: String,
    },
    SmithWaterman {
        s1: String,
        s2: String,
    },
    Gotoh {
        s1: String,
        s2: String,
    },
    Jaccard {
        s1: String,
        s2: String,
    },
    Sorensen {
        s1: String,
        s2: String,
    },
    Tversky {
        s1: String,
        s2: String,
    },
    Overlap {
        s1: String,
        s2: String,
    },
    Cosine {
        s1: String,
        s2: String,
    },
    Tanimoto {
        s1: String,
        s2: String,
    },
    MongeElkan {
        s1: String,
        s2: String,
    },
    Bag {
        s1: String,
        s2: String,
    },
    Lcsseq {
        s1: String,
        s2: String,
    },
    Lcsstr {
        s1: String,
        s2: String,
    },
    RatcliffObershelp {
        s1: String,
        s2: String,
    },
    Prefix {
        s1: String,
        s2: String,
    },
    Postfix {
        s1: String,
        s2: String,
    },
    Length {
        s1: String,
        s2: String,
    },
    Identity {
        s1: String,
        s2: String,
    },
    Matrix {
        s1: String,
        s2: String,
    },
    Mra {
        s1: String,
        s2: String,
    },
    Editex {
        s1: String,
        s2: String,
    },
    ArithNcd {
        s1: String,
        s2: String,
    },
    RleNcd {
        s1: String,
        s2: String,
    },
    BwtrleNcd {
        s1: String,
        s2: String,
    },
    SqrtNcd {
        s1: String,
        s2: String,
    },
    EntropyNcd {
        s1: String,
        s2: String,
    },
    Bz2Ncd {
        s1: String,
        s2: String,
    },
    LzmaNcd {
        s1: String,
        s2: String,
    },
    ZlibNcd {
        s1: String,
        s2: String,
    },
    /// Euclidean (L2) distance
    Euclidean {
        #[arg(long)]
        squared: bool,
        #[command(flatten)]
        vectors: VectorArgs,
    },
    /// Manhattan (L1) distance
    Manhattan(VectorArgs),
    /// Chebyshev (maximum coordinate difference) distance
    Chebyshev(VectorArgs),
    /// Minkowski (Lp) distance
    Minkowski {
        /// Minkowski order (at least 1)
        #[arg(long, default_value = "2", value_parser = parse_p)]
        p: f64,
        /// Positive uniform coordinate weight
        #[arg(long, default_value = "1", value_parser = parse_weight)]
        weight: f64,
        #[command(flatten)]
        vectors: VectorArgs,
    },
    /// Correlation distance (1 - correlation coefficient)
    Correlation(VectorArgs),
    /// Kulsinski dissimilarity (values greater than 0.5 are treated as 1)
    Kulsinski(VectorArgs),
    /// Mahalanobis distance using a covariance matrix
    Mahalanobis {
        /// Covariance matrix, comma-separated columns and semicolon-separated rows
        #[arg(long, value_name = "MATRIX")]
        covariance: String,
        #[command(flatten)]
        vectors: VectorArgs,
    },
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Hamming { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!("{}", edit::hamming::Hamming.distance(&c1, &c2));
        }
        Commands::Levenshtein { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!("{}", edit::levenshtein::Levenshtein.distance(&c1, &c2));
        }
        Commands::DamerauLevenshtein { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!(
                "{}",
                edit::damerau_levenshtein::DamerauLevenshtein::new().distance(&c1, &c2)
            );
        }
        Commands::Jaro { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!("{}", edit::jaro::Jaro::jaro().similarity(&c1, &c2));
        }
        Commands::JaroWinkler { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!(
                "{}",
                edit::jaro_winkler::JaroWinkler::new().similarity(&c1, &c2)
            );
        }
        Commands::StrCmp95 { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!("{}", edit::strcmp95::StrCmp95::new().similarity(&c1, &c2));
        }
        Commands::Mlipns { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!("{}", edit::mlipns::MLIPNS::new().similarity(&c1, &c2));
        }
        Commands::NeedlemanWunsch { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!(
                "{}",
                edit::needleman_wunsch::NeedlemanWunsch::new().similarity(&c1, &c2)
            );
        }
        Commands::SmithWaterman { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!(
                "{}",
                edit::smith_waterman::SmithWaterman::new().similarity(&c1, &c2)
            );
        }
        Commands::Gotoh { s1, s2 } => {
            let c1: Vec<char> = s1.chars().collect();
            let c2: Vec<char> = s2.chars().collect();
            println!("{}", edit::gotoh::Gotoh::new().similarity(&c1, &c2));
        }
        Commands::Jaccard { s1, s2 } => {
            println!("{}", token::jaccard::Jaccard::new().similarity(&s1, &s2));
        }
        Commands::Sorensen { s1, s2 } => {
            println!("{}", token::sorensen::Sorensen::new().similarity(&s1, &s2));
        }
        Commands::Tversky { s1, s2 } => {
            println!("{}", token::tversky::Tversky::new().similarity(&s1, &s2));
        }
        Commands::Overlap { s1, s2 } => {
            println!("{}", token::overlap::Overlap::new().similarity(&s1, &s2));
        }
        Commands::Cosine { s1, s2 } => {
            println!("{}", token::cosine::Cosine::new().similarity(&s1, &s2));
        }
        Commands::Tanimoto { s1, s2 } => {
            println!("{}", token::tanimoto::Tanimoto::new().similarity(&s1, &s2));
        }
        Commands::MongeElkan { s1, s2 } => {
            println!(
                "{}",
                token::monge_elkan::MongeElkan::new().similarity(&s1, &s2)
            );
        }
        Commands::Bag { s1, s2 } => {
            println!("{}", token::bag::Bag::new().distance(&s1, &s2));
        }
        Commands::Lcsseq { s1, s2 } => {
            println!("{}", seq::lcsseq::LCSSeq::new().similarity(&s1, &s2));
        }
        Commands::Lcsstr { s1, s2 } => {
            println!("{}", seq::lcsstr::LCSStr::new().similarity(&s1, &s2));
        }
        Commands::RatcliffObershelp { s1, s2 } => {
            println!(
                "{}",
                seq::ratcliff_obershelp::RatcliffObershelp::new().similarity(&s1, &s2)
            );
        }
        Commands::Prefix { s1, s2 } => {
            println!("{}", simple::prefix::Prefix::new().similarity(&s1, &s2));
        }
        Commands::Postfix { s1, s2 } => {
            println!("{}", simple::postfix::Postfix::new().similarity(&s1, &s2));
        }
        Commands::Length { s1, s2 } => {
            println!("{}", simple::length::Length::new().distance(&s1, &s2));
        }
        Commands::Identity { s1, s2 } => {
            println!("{}", simple::identity::Identity::new().similarity(&s1, &s2));
        }
        Commands::Matrix { s1, s2 } => {
            println!("{}", simple::matrix::Matrix::new().similarity(&s1, &s2));
        }
        Commands::Mra { s1, s2 } => {
            println!("{}", phonetic::mra::MRA::new().distance(&s1, &s2));
        }
        Commands::Editex { s1, s2 } => {
            println!("{}", phonetic::editex::Editex::new().distance(&s1, &s2));
        }
        Commands::ArithNcd { s1, s2 } => {
            println!(
                "{}",
                compression::arith_ncd::ArithNCD::new().distance(&s1, &s2)
            );
        }
        Commands::RleNcd { s1, s2 } => {
            println!("{}", compression::rle_ncd::RLENCD::new().distance(&s1, &s2));
        }
        Commands::BwtrleNcd { s1, s2 } => {
            println!(
                "{}",
                compression::bwtrle_ncd::BWTRLENCD::new().distance(&s1, &s2)
            );
        }
        Commands::SqrtNcd { s1, s2 } => {
            println!(
                "{}",
                compression::sqrt_ncd::SqrtNCD::new().distance(&s1, &s2)
            );
        }
        Commands::EntropyNcd { s1, s2 } => {
            println!(
                "{}",
                compression::entropy_ncd::EntropyNCD::new().distance(&s1, &s2)
            );
        }
        Commands::Bz2Ncd { s1, s2 } => {
            println!("{}", compression::bz2_ncd::BZ2NCD::new().distance(&s1, &s2));
        }
        Commands::LzmaNcd { s1, s2 } => {
            println!(
                "{}",
                compression::lzma_ncd::LZMANCD::new().distance(&s1, &s2)
            );
        }
        Commands::ZlibNcd { s1, s2 } => {
            println!(
                "{}",
                compression::zlib_ncd::ZLIBNCD::new().distance(&s1, &s2)
            );
        }
        Commands::Euclidean { squared, vectors } => {
            print_distance(vectors, Euclidean { squared });
        }
        Commands::Manhattan(vectors) => print_distance(vectors, Manhattan),
        Commands::Chebyshev(vectors) => print_distance(vectors, Chebyshev),
        Commands::Minkowski { p, weight, vectors } => {
            print_distance(vectors, Minkowski::new(p, weight));
        }
        Commands::Correlation(vectors) => print_distance(vectors, Correlation),
        Commands::Kulsinski(vectors) => print_distance(vectors, Kulsinski),
        Commands::Mahalanobis {
            covariance,
            vectors,
        } => {
            vector_output(vectors, |a, b| {
                let inverse = inverse_covariance(&covariance, a.len())?;
                Ok(Mahalanobis::with_inverse_covariance(inverse).vector_distance(a, b))
            });
        }
    }
}
