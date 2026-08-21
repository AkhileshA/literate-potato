# Project 5: Machine Learning Pipeline (Advanced)

## Overview
Build a complete ML pipeline for a classification task using a real dataset.

**Level**: Advanced
**Skills**: pandas, scikit-learn, NumPy, data cleaning, model evaluation, deployment

## Requirements

### Core Features
1. Data exploration and visualization
2. Data cleaning and preprocessing
3. Feature engineering
4. Model training and comparison
5. Hyperparameter tuning
6. Model evaluation
7. Model persistence and deployment

### Stretch Features
- Feature importance analysis
- Cross-validation strategies
- Ensemble methods
- Model serving API
- Monitoring and retraining

## Setup

```bash
pip install pandas numpy scikit-learn matplotlib seaborn \
    jupyter fastapi uvicorn joblib pytest

# Or use scikit-learn's built-in datasets for practice
```

## Implementation Guide

### Step 1: Data Exploration

```python
# exploration.py
import pandas as pd
import matplotlib.pyplot as plt
import seaborn as sns


def explore_dataset(df: pd.DataFrame) -> None:
    """Comprehensive data exploration."""
    print("=== SHAPE ===")
    print(f"Rows: {df.shape[0]}, Columns: {df.shape[1]}")
    print()
    
    print("=== DATA TYPES ===")
    print(df.dtypes)
    print()
    
    print("=== MISSING VALUES ===")
    missing = df.isnull().sum()
    print(missing[missing > 0])
    print()
    
    print("=== STATISTICS ===")
    print(df.describe())
    print()
    
    print("=== TARGET DISTRIBUTION ===")
    print(df['target'].value_counts(normalize=True))
    print()
    
    print("=== DUPLICATES ===")
    print(f"Duplicate rows: {df.duplicated().sum()}")
```

### Step 2: Data Cleaning

```python
# cleaning.py
import pandas as pd
from typing import List, Optional


class DataCleaner:
    """Pipeline of cleaning operations."""
    
    def __init__(self, df: pd.DataFrame):
        self.df = df.copy()
    
    def drop_duplicates(self) -> "DataCleaner":
        self.df = self.df.drop_duplicates()
        return self
    
    def drop_columns(self, columns: List[str]) -> "DataCleaner":
        self.df = self.df.drop(columns=columns, errors="ignore")
        return self
    
    def handle_missing_numeric(self, strategy: str = "median") -> "DataCleaner":
        """Handle missing numeric values."""
        numeric_cols = self.df.select_dtypes(include=["number"]).columns
        for col in numeric_cols:
            if self.df[col].isnull().any():
                if strategy == "median":
                    self.df[col] = self.df[col].fillna(self.df[col].median())
                elif strategy == "mean":
                    self.df[col] = self.df[col].fillna(self.df[col].mean())
                elif strategy == "zero":
                    self.df[col] = self.df[col].fillna(0)
        return self
    
    def handle_missing_categorical(self, value: str = "unknown") -> "DataCleaner":
        """Handle missing categorical values."""
        cat_cols = self.df.select_dtypes(include=["object", "category"]).columns
        self.df[cat_cols] = self.df[cat_cols].fillna(value)
        return self
    
    def remove_outliers(self, columns: List[str], threshold: float = 3.0) -> "DataCleaner":
        """Remove outliers using IQR method."""
        for col in columns:
            if col not in self.df.columns:
                continue
            q1 = self.df[col].quantile(0.25)
            q3 = self.df[col].quantile(0.75)
            iqr = q3 - q1
            lower = q1 - threshold * iqr
            upper = q3 + threshold * iqr
            self.df = self.df[(self.df[col] >= lower) & (self.df[col] <= upper)]
        return self
    
    def get_result(self) -> pd.DataFrame:
        return self.df


# Usage
cleaner = DataCleaner(raw_df)
clean_df = (
    cleaner
    .drop_duplicates()
    .drop_columns(["id", "timestamp"])
    .handle_missing_numeric("median")
    .handle_missing_categorical("unknown")
    .get_result()
)
```

### Step 3: Feature Engineering

```python
# features.py
import pandas as pd
import numpy as np
from sklearn.preprocessing import StandardScaler, OneHotEncoder, LabelEncoder


def engineer_features(df: pd.DataFrame) -> pd.DataFrame:
    """Create new features from existing data."""
    df = df.copy()
    
    # Date features
    if "date" in df.columns:
        df["date"] = pd.to_datetime(df["date"])
        df["year"] = df["date"].dt.year
        df["month"] = df["date"].dt.month
        df["day_of_week"] = df["date"].dt.dayofweek
        df["is_weekend"] = df["date"].dt.dayofweek >= 5
        df = df.drop(columns=["date"])
    
    # Interaction features
    if {"length", "width"}.issubset(df.columns):
        df["area"] = df["length"] * df["width"]
    
    if {"price", "quantity"}.issubset(df.columns):
        df["total_value"] = df["price"] * df["quantity"]
    
    # Aggregations (if repeated entities)
    if "user_id" in df.columns:
        user_counts = df.groupby("user_id")["user_id"].transform("count")
        df["user_activity"] = user_counts
    
    return df


def get_feature_columns(df: pd.DataFrame, target: str) -> List[str]:
    """Identify feature columns (exclude target and identifiers)."""
    exclude = {target, "id"}
    return [col for col in df.columns if col not in exclude]
```

### Step 4: Preprocessing Pipeline

```python
# preprocessing.py
from sklearn.compose import ColumnTransformer
from sklearn.impute import SimpleImputer
from sklearn.pipeline import Pipeline
from sklearn.preprocessing import StandardScaler, OneHotEncoder


def build_preprocessor(numeric_cols: List[str], categorical_cols: List[str]):
    """Build a reusable preprocessing pipeline."""
    
    numeric_transformer = Pipeline(steps=[
        ("imputer", SimpleImputer(strategy="median")),
        ("scaler", StandardScaler()),
    ])
    
    categorical_transformer = Pipeline(steps=[
        ("imputer", SimpleImputer(strategy="constant", fill_value="missing")),
        ("onehot", OneHotEncoder(handle_unknown="ignore", sparse_output=False)),
    ])
    
    preprocessor = ColumnTransformer(
        transformers=[
            ("num", numeric_transformer, numeric_cols),
            ("cat", categorical_transformer, categorical_cols),
        ]
    )
    
    return preprocessor
```

### Step 5: Model Comparison

```python
# models.py
from sklearn.model_selection import cross_val_score, StratifiedKFold
from sklearn.linear_model import LogisticRegression
from sklearn.ensemble import RandomForestClassifier, GradientBoostingClassifier
from sklearn.svm import SVC
from sklearn.tree import DecisionTreeClassifier
from sklearn.metrics import accuracy_score, f1_score, roc_auc_score


def compare_models(X, y, models: dict = None):
    """Train and compare multiple models with cross-validation."""
    if models is None:
        models = {
            "Logistic Regression": LogisticRegression(max_iter=1000),
            "Decision Tree": DecisionTreeClassifier(max_depth=5, random_state=42),
            "Random Forest": RandomForestClassifier(n_estimators=100, random_state=42),
            "Gradient Boosting": GradientBoostingClassifier(random_state=42),
            "SVM (RBF)": SVC(kernel="rbf", probability=True, random_state=42),
        }
    
    cv = StratifiedKFold(n_splits=5, shuffle=True, random_state=42)
    results = {}
    
    for name, model in models.items():
        scores = cross_val_score(model, X, y, cv=cv, scoring="f1_weighted")
        results[name] = {
            "mean_f1": scores.mean(),
            "std_f1": scores.std(),
            "scores": scores,
        }
        print(f"{name}: {scores.mean():.4f} +/- {scores.std():.4f}")
    
    return results
```

### Step 6: Hyperparameter Tuning

```python
# tuning.py
from sklearn.model_selection import GridSearchCV, RandomizedSearchCV
from sklearn.ensemble import RandomForestClassifier
import numpy as np


def tune_random_forest(X_train, y_train):
    """Grid search for Random Forest."""
    param_grid = {
        "n_estimators": [50, 100, 200],
        "max_depth": [None, 10, 20, 30],
        "min_samples_split": [2, 5, 10],
        "min_samples_leaf": [1, 2, 4],
    }
    
    rf = RandomForestClassifier(random_state=42)
    grid = GridSearchCV(
        rf,
        param_grid,
        cv=5,
        scoring="f1_weighted",
        n_jobs=-1,
        verbose=1,
    )
    grid.fit(X_train, y_train)
    
    print(f"Best parameters: {grid.best_params_}")
    print(f"Best score: {grid.best_score_:.4f}")
    return grid.best_estimator_


def tune_randomized(X_train, y_train):
    """Randomized search - faster for large spaces."""
    param_dist = {
        "n_estimators": np.arange(50, 300, 50),
        "max_depth": [None] + list(np.arange(5, 50, 5)),
        "max_features": ["sqrt", "log2", None],
    }
    
    rf = RandomForestClassifier(random_state=42)
    random_search = RandomizedSearchCV(
        rf,
        param_dist,
        n_iter=50,
        cv=5,
        scoring="f1_weighted",
        n_jobs=-1,
        random_state=42,
    )
    random_search.fit(X_train, y_train)
    return random_search.best_estimator_
```

### Step 7: Full Training Pipeline

```python
# train.py
import pandas as pd
import numpy as np
from sklearn.model_selection import train_test_split
from sklearn.metrics import classification_report, confusion_matrix, ConfusionMatrixDisplay
from sklearn.pipeline import Pipeline
import joblib
import matplotlib.pyplot as plt

from cleaning import DataCleaner
from features import engineer_features, get_feature_columns
from preprocessing import build_preprocessor
from models import compare_models


def train_pipeline(df: pd.DataFrame, target: str, save_path: str = "model.joblib"):
    """Complete training pipeline."""
    # 1. Clean
    df = (
        DataCleaner(df)
        .drop_duplicates()
        .handle_missing_numeric("median")
        .handle_missing_categorical("unknown")
        .get_result()
    )
    
    # 2. Feature engineering
    df = engineer_features(df)
    
    # 3. Split
    X = df.drop(columns=[target])
    y = df[target]
    X_train, X_test, y_train, y_test = train_test_split(
        X, y, test_size=0.2, random_state=42, stratify=y
    )
    
    # 4. Preprocessor
    feature_cols = get_feature_columns(X, target)
    numeric_cols = X[feature_cols].select_dtypes(include=["number"]).columns.tolist()
    categorical_cols = X[feature_cols].select_dtypes(include=["object", "category"]).columns.tolist()
    
    preprocessor = build_preprocessor(numeric_cols, categorical_cols)
    
    # 5. Compare models
    from sklearn.pipeline import make_pipeline
    models = {
        "Random Forest": RandomForestClassifier(n_estimators=100, random_state=42),
        "Gradient Boosting": GradientBoostingClassifier(random_state=42),
    }
    
    # Build full pipelines (preprocess + model)
    full_models = {
        name: make_pipeline(preprocessor, model)
        for name, model in models.items()
    }
    
    results = compare_models(X_train, y_train, full_models)
    
    # 6. Train best model
    best_name = max(results, key=lambda k: results[k]["mean_f1"])
    best_pipeline = full_models[best_name]
    best_pipeline.fit(X_train, y_train)
    
    # 7. Evaluate
    y_pred = best_pipeline.predict(X_test)
    print(f"\n=== BEST MODEL: {best_name} ===")
    print(classification_report(y_test, y_pred))
    
    # Confusion matrix
    cm = confusion_matrix(y_test, y_pred)
    disp = ConfusionMatrixDisplay(confusion_matrix=cm)
    disp.plot()
    plt.savefig("confusion_matrix.png")
    
    # 8. Save
    joblib.dump(best_pipeline, save_path)
    print(f"\nModel saved to {save_path}")
    
    return best_pipeline
```

### Step 8: Model Serving API

```python
# serve.py
import joblib
import numpy as np
import pandas as pd
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from typing import Optional, Any

# Load model
model = joblib.load("model.joblib")

app = FastAPI(title="ML Model API")


class PredictionInput(BaseModel):
    """Schema for prediction requests."""
    features: dict[str, Any]
    # Or use specific fields:
    # age: float
    # income: float
    # ...


class PredictionOutput(BaseModel):
    prediction: Any
    probability: Optional[float] = None


@app.post("/predict", response_model=PredictionOutput)
def predict(input_data: PredictionInput):
    try:
        # Convert to DataFrame (single row)
        df = pd.DataFrame([input_data.features])
        
        # Predict
        prediction = model.predict(df)[0]
        
        # Probability if available
        probability = None
        if hasattr(model, "predict_proba"):
            proba = model.predict_proba(df)[0]
            probability = float(proba.max())
        
        return PredictionOutput(
            prediction=prediction.item(),
            probability=probability,
        )
    except Exception as e:
        raise HTTPException(status_code=400, detail=f"Prediction failed: {e}")


@app.get("/health")
def health():
    return {"status": "ok", "model_loaded": model is not None}


@app.get("/model/info")
def model_info():
    return {
        "type": type(model).__name__,
        "classes": list(model.classes_) if hasattr(model, "classes_") else None,
    }
```

### Step 9: Tests

```python
# tests/test_pipeline.py
import pytest
import pandas as pd
import numpy as np
from sklearn.ensemble import RandomForestClassifier
from sklearn.pipeline import Pipeline
from sklearn.preprocessing import StandardScaler

from cleaning import DataCleaner
from features import engineer_features


@pytest.fixture
def sample_data():
    """Create synthetic test data."""
    np.random.seed(42)
    n = 200
    df = pd.DataFrame({
        "age": np.random.randint(18, 80, n),
        "income": np.random.normal(50000, 15000, n),
        "category": np.random.choice(["A", "B", "C"], n),
        "target": np.random.randint(0, 2, n),
    })
    # Add some missing values
    df.loc[0, "age"] = np.nan
    df.loc[1, "category"] = np.nan
    return df


def test_cleaner_fills_missing(sample_data):
    cleaned = (
        DataCleaner(sample_data)
        .handle_missing_numeric("median")
        .handle_missing_categorical("unknown")
        .get_result()
    )
    assert cleaned["age"].isnull().sum() == 0
    assert cleaned["category"].isnull().sum() == 0
    assert cleaned["category"].iloc[1] == "unknown"


def test_cleaner_drops_duplicates(sample_data):
    dup_df = pd.concat([sample_data, sample_data.iloc[[0]]])
    cleaned = DataCleaner(dup_df).drop_duplicates().get_result()
    assert len(cleaned) == len(sample_data)


def test_feature_engineering():
    df = pd.DataFrame({
        "length": [2, 3],
        "width": [4, 5],
        "date": ["2024-01-01", "2024-06-15"],
    })
    result = engineer_features(df)
    assert "area" in result.columns
    assert result["area"].tolist() == [8, 15]
    assert "year" in result.columns
    assert "is_weekend" in result.columns


def test_pipeline_trains(sample_data):
    X = sample_data.drop(columns=["target"])
    y = sample_data["target"]
    
    model = Pipeline([
        ("scaler", StandardScaler()),
        ("model", RandomForestClassifier(n_estimators=10, random_state=42)),
    ])
    model.fit(X.select_dtypes(include=["number"]), y)
    
    assert model.score(X.select_dtypes(include=["number"]), y) > 0.4
```

## Visualization Guide

```python
# visualizations.py
import matplotlib.pyplot as plt
import seaborn as sns


def plot_target_distribution(df, target: str, output: str = "target_dist.png"):
    plt.figure(figsize=(8, 5))
    df[target].value_counts().plot(kind="bar")
    plt.title(f"Distribution of {target}")
    plt.xticks(rotation=45)
    plt.tight_layout()
    plt.savefig(output)
    plt.close()


def plot_correlation_matrix(df, numeric_cols: list, output: str = "correlation.png"):
    plt.figure(figsize=(12, 10))
    corr = df[numeric_cols].corr()
    sns.heatmap(corr, annot=True, fmt=".2f", cmap="coolwarm")
    plt.title("Feature Correlation Matrix")
    plt.tight_layout()
    plt.savefig(output)
    plt.close()


def plot_feature_importance(model, feature_names: list, output: str = "importance.png"):
    if hasattr(model, "feature_importances_"):
        importances = model.feature_importances_
        indices = np.argsort(importances)[::-1][:20]
        
        plt.figure(figsize=(10, 6))
        plt.barh(range(len(indices)), importances[indices])
        plt.yticks(range(len(indices)), [feature_names[i] for i in indices])
        plt.xlabel("Importance")
        plt.title("Feature Importance")
        plt.tight_layout()
        plt.savefig(output)
        plt.close()
```

## Deployment Options

### 1. Batch Prediction

```python
# batch_predict.py
import pandas as pd
import joblib
from pathlib import Path


def batch_predict(input_path: Path, output_path: Path):
    """Predict on a batch of new data."""
    model = joblib.load("model.joblib")
    
    df = pd.read_csv(input_path)
    predictions = model.predict(df)
    probabilities = model.predict_proba(df)[:, 1] if hasattr(model, "predict_proba") else None
    
    df["prediction"] = predictions
    if probabilities is not None:
        df["probability"] = probabilities
    
    df.to_csv(output_path, index=False)
    print(f"Predictions saved to {output_path}")
```

### 2. Real-time API (FastAPI)

```python
# Run:
# uvicorn serve:app --host 0.0.0.0 --port 8000
# Test:
# curl -X POST http://localhost:8000/predict \
#   -H "Content-Type: application/json" \
#   -d '{"features": {"age": 35, "income": 60000, "category": "B"}}'
```

### 3. Scheduled Retraining

```python
# retrain_job.py (run with cron)
def retrain():
    """Retrain model with new data."""
    new_data = load_latest_data()
    model = train_pipeline(new_data, target="target", save_path="model.joblib")
    print(f"Model retrained at {datetime.now()}")

# Cron: 0 2 * * 0  python retrain_job.py  # Weekly Sunday 2am
```

## Acceptance Criteria

- [ ] Data exploration documented with visualizations
- [ ] Cleaning pipeline handles missing values and duplicates
- [ ] Feature engineering adds meaningful features
- [ ] At least 3 models compared with cross-validation
- [ ] Hyperparameter tuning improves the best model
- [ ] Model evaluated with classification report and confusion matrix
- [ ] Model saved and loadable
- [ ] Serving API works for single predictions
- [ ] Tests pass with `pytest`

## Showcase Tips
1. Use a real dataset from Kaggle/UCI
2. Create a Jupyter notebook walkthrough
3. Build a small web dashboard for predictions
4. Track experiments with MLflow
5. Document insights discovered during EDA

## Course Complete!

 You've now completed all course modules and projects!

### Final Portfolio Checklist
- [ ] Beginner concepts solid (8 modules)
- [ ] Intermediate concepts solid (8 modules)
- [ ] Advanced concepts solid (8 modules)
- [ ] At least 2 projects built and deployed
- [ ] Code is tested and documented
- [ ] GitHub profile showcases your work

Keep building. Happy coding!