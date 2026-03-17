pub fn quicksort<T: Ord>(arr: &mut [T]) {
    let len = arr.len();
    if len <= 1 {
        return;
    }
    quicksort_range(arr, 0, len - 1);
}

fn quicksort_range<T: Ord>(arr: &mut [T], low: usize, high: usize) {
    if low < high {
        let pivot = partition(arr, low, high);
        if pivot > 0 {
            quicksort_range(arr, low, pivot - 1);
        }
        quicksort_range(arr, pivot + 1, high);
    }
}

fn partition<T: Ord>(arr: &mut [T], low: usize, high: usize) -> usize {
    let mut i = low;
    for j in low..high {
        if arr[j] <= arr[high] {
            arr.swap(i, j);
            i += 1;
        }
    }
    arr.swap(i, high);
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_empty() {
        let mut v: Vec<i32> = vec![];
        quicksort(&mut v);
        assert_eq!(v, vec![]);
    }

    #[test]
    fn test_single() {
        let mut v = vec![42];
        quicksort(&mut v);
        assert_eq!(v, vec![42]);
    }

    #[test]
    fn test_sorted() {
        let mut v = vec![1, 2, 3, 4, 5];
        quicksort(&mut v);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_reverse_sorted() {
        let mut v = vec![5, 4, 3, 2, 1];
        quicksort(&mut v);
        assert_eq!(v, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_unsorted() {
        let mut v = vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3];
        quicksort(&mut v);
        assert_eq!(v, vec![1, 1, 2, 3, 3, 4, 5, 5, 6, 9]);
    }

    #[test]
    fn test_duplicates() {
        let mut v = vec![2, 2, 2, 2];
        quicksort(&mut v);
        assert_eq!(v, vec![2, 2, 2, 2]);
    }

    #[test]
    fn test_strings() {
        let mut v = vec!["banana", "apple", "cherry", "date"];
        quicksort(&mut v);
        assert_eq!(v, vec!["apple", "banana", "cherry", "date"]);
    }
}
